//! Checks on the delivery layer: handlers, policies, props, error registration, and the feature
//! rule files that describe them.

use syn::visit::{self, Visit};
use syn::{
    Expr, ExprMethodCall, ExprPath, Fields, GenericArgument, ImplItem, Item, LitStr, PathArguments, Type, TypePath,
    Visibility,
};

use crate::violation::Violation;

pub const AUTHORIZE_FIRST: &str = "a handler authorizes before it calls an Action or Query, and calls at most one";
pub const INDEX_PAGINATES: &str = "an index handler sends its list as a page, with `PaginationProps`";
pub const POLICY_PERMISSIONS: &str = "a policy decides by permission (`has_permission`), never by role name";
pub const PROPS_NO_MODELS: &str = "props hold plain fields, never a model";
pub const PROPS_NO_SECRETS: &str = "props never carry a password, token, or secret";
pub const API_SCOPES_RECORDS: &str = "an API handler finds a record through the actor, never by binding a model";
pub const ERRORS_RENDERED: &str = "every `DomainError` is rendered with `domain_error::<T>` in src/app.rs";
pub const RULE_FILE_COMPLETE: &str = "a feature's rule file names every Action, Query, and error variant";

const SECRET_NAMES: [&str; 4] = ["password", "token", "secret", "remember"];

/// Handlers that call a use case with no policy, each with the reason. Only guest-facing handlers
/// belong here: a signed-in handler always has a policy to ask. Keep it short.
const ALLOWED_WITHOUT_AUTHORIZE: &[(&str, &str, &str)] = &[
    (
        "src/http/handlers/registrations.rs",
        "store",
        "anyone may register; the route is guest-only and throttled",
    ),
    (
        "src/http/handlers/password_resets.rs",
        "update",
        "the emailed single-use token, which the broker checks first, is the authorization",
    ),
    (
        "src/http/handlers/api/v1/registrations.rs",
        "store",
        "anyone may register; the route is throttled",
    ),
    (
        "src/http/handlers/api/v1/password_resets.rs",
        "update",
        "the emailed single-use token, which the broker checks first, is the authorization",
    ),
    (
        "src/http/handlers/api/v1/sessions.rs",
        "store",
        "the password, checked first under the login limit, is the authorization",
    ),
    (
        "src/http/handlers/passkey_sessions.rs",
        "create",
        "it starts a sign-in and reads nothing; the route is guest-only and throttled",
    ),
    (
        "src/http/handlers/passkey_sessions.rs",
        "store",
        "the passkey, which the Action checks, is the authorization",
    ),
    (
        "src/http/handlers/two_factor_challenges.rs",
        "store",
        "the password proven before it, held in the session, and the code are the authorization",
    ),
    (
        "src/http/handlers/api/v1/two_factor_challenges.rs",
        "store",
        "the challenge the right password earned and the code are the authorization",
    ),
    (
        "src/http/handlers/oauth/clients.rs",
        "store",
        "any app may register; it gains nothing until a user approves it, and the route is throttled",
    ),
    (
        "src/http/handlers/oauth/tokens.rs",
        "store",
        "the single-use code or refresh token, which the Action checks, is the authorization",
    ),
];

/// Fields named like a secret that may leave the server, each with the reason.
const ALLOWED_SECRETS: &[(&str, &str, &str)] = &[
    (
        "ApiTokenIndexProps",
        "tokens",
        "rows about tokens, which hold no secret",
    ),
    ("NewApiToken", "secret", "flashed once, for the owner to copy"),
    (
        "IssuedTokenResource",
        "token",
        "the answer to the request that created it",
    ),
    (
        "LoginChallengeResource",
        "challenge_token",
        "the answer to the login that earned it, worth nothing without a code",
    ),
    (
        "AuthorizationServerResource",
        "token_endpoint",
        "an address, not a token",
    ),
    (
        "AuthorizationServerResource",
        "token_endpoint_auth_methods_supported",
        "names of methods, not a token",
    ),
    (
        "RegisteredClientResource",
        "token_endpoint_auth_method",
        "the name of a method, not a token",
    ),
    ("AppTokensResource", "token_type", "the word Bearer"),
    (
        "AppTokensResource",
        "access_token",
        "the answer to the app's own exchange",
    ),
    (
        "AppTokensResource",
        "refresh_token",
        "the answer to the app's own exchange",
    ),
];

/// Checks the handler functions of one file under `src/http/handlers/`.
pub fn handlers(file: &str, source: &str) -> Vec<Violation> {
    let Ok(parsed) = syn::parse_file(source) else {
        return Vec::new();
    };
    let mut violations = Vec::new();
    for item in &parsed.items {
        let Item::Fn(function) = item else { continue };
        let name = function.sig.ident.to_string();
        let mut calls = HandlerCalls::default();
        calls.visit_block(&function.block);

        if name == "index" && !calls.paginates {
            violations.push(Violation {
                file: file.to_string(),
                item: format!("{name}: no PaginationProps"),
                rule: INDEX_PAGINATES,
                fix: "return a Paginator from the index Query and send `PaginationProps::from(&page)`; see \
                      src/http/handlers/settings/roles.rs and .ai/rules/handlers.md"
                    .to_string(),
            });
        }
        let allowed = ALLOWED_WITHOUT_AUTHORIZE
            .iter()
            .any(|(allowed_file, function, _)| *allowed_file == file && *function == name);
        if let Some(early) = calls.before_authorize.as_ref().filter(|_| !allowed) {
            violations.push(Violation {
                file: file.to_string(),
                item: format!("{name}: {early} before authorize"),
                rule: AUTHORIZE_FIRST,
                fix: "call `actor.user().authorize(Policy::ability, ()).await?` first; see \
                      src/http/handlers/settings/roles.rs and .ai/rules/handlers.md"
                    .to_string(),
            });
        }
        if calls.use_cases.len() > 1 {
            violations.push(Violation {
                file: file.to_string(),
                item: format!("{name}: {}", calls.use_cases.join(", ")),
                rule: AUTHORIZE_FIRST,
                fix: "give the use case one Action or Query that does all of it; see .ai/rules/handlers.md".to_string(),
            });
        }
    }
    violations
}

#[derive(Default)]
struct HandlerCalls {
    authorized: bool,
    before_authorize: Option<String>,
    use_cases: Vec<String>,
    paginates: bool,
}

impl<'ast> Visit<'ast> for HandlerCalls {
    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        if call.method == "authorize" {
            self.authorized = true;
        } else if call.method == "handle"
            && let Expr::Path(receiver) = call.receiver.as_ref()
            && let Some(name) = receiver.path.segments.last().map(|segment| segment.ident.to_string())
            && (name.ends_with("Action") || name.ends_with("Query"))
        {
            if !self.authorized && self.before_authorize.is_none() {
                self.before_authorize = Some(name.clone());
            }
            self.use_cases.push(name);
        }
        visit::visit_expr_method_call(self, call);
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        if path.segments.iter().any(|segment| segment.ident == "PaginationProps") {
            self.paginates = true;
        }
        visit::visit_path(self, path);
    }
}

/// Checks the bodies of one `policies.rs`: an ability that reads role names breaks when a role is
/// renamed and hides a permission the user never sees on the roles page.
pub fn policies(file: &str, source: &str) -> Vec<Violation> {
    let Ok(parsed) = syn::parse_file(source) else {
        return Vec::new();
    };
    let mut finder = RoleNames {
        function: String::new(),
        found: Vec::new(),
    };
    for item in &parsed.items {
        match item {
            Item::Impl(block) => {
                for item in &block.items {
                    if let ImplItem::Fn(function) = item {
                        finder.function = function.sig.ident.to_string();
                        finder.visit_block(&function.block);
                    }
                }
            }
            Item::Fn(function) => {
                finder.function = function.sig.ident.to_string();
                finder.visit_block(&function.block);
            }
            _ => {}
        }
    }
    finder
        .found
        .into_iter()
        .map(|item| Violation {
            file: file.to_string(),
            item,
            rule: POLICY_PERMISSIONS,
            fix: "check a `SystemPermission` with `has_permission(user, ..)`; see \
                  src/features/access_control/policies.rs and .ai/rules/policies.md"
                .to_string(),
        })
        .collect()
}

struct RoleNames {
    function: String,
    found: Vec<String>,
}

impl<'ast> Visit<'ast> for RoleNames {
    fn visit_expr_path(&mut self, expr: &'ast ExprPath) {
        let segments: Vec<String> = expr
            .path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect();
        if segments.iter().any(|segment| segment == "SUPER_ADMIN") {
            self.found.push(format!("{}: SUPER_ADMIN", self.function));
        } else if segments.ends_with(&["Role".to_string(), "name".to_string()]) {
            self.found.push(format!("{}: Role::name", self.function));
        }
        visit::visit_expr_path(self, expr);
    }

    fn visit_lit_str(&mut self, literal: &'ast LitStr) {
        self.found.push(format!("{}: {:?}", self.function, literal.value()));
    }
}

/// Checks the structs of one file under `src/http/props/`. `models` are the app's model types.
pub fn props(file: &str, source: &str, models: &[String]) -> Vec<Violation> {
    let Ok(parsed) = syn::parse_file(source) else {
        return Vec::new();
    };
    let mut violations = Vec::new();
    for item in &parsed.items {
        let Item::Struct(item) = item else { continue };
        let Fields::Named(fields) = &item.fields else { continue };
        for field in &fields.named {
            let Some(name) = field.ident.as_ref().map(ToString::to_string) else {
                continue;
            };
            let mut types = TypeNames(Vec::new());
            types.visit_type(&field.ty);
            if let Some(model) = types.0.iter().find(|ty| models.contains(ty)) {
                violations.push(Violation {
                    file: file.to_string(),
                    item: format!("{}.{name}: {model}", item.ident),
                    rule: PROPS_NO_MODELS,
                    fix: format!(
                        "send a props row built `From<&{model}>` with only the fields the page shows; see \
                         src/http/props/settings/roles.rs and .ai/rules/props.md"
                    ),
                });
            } else if SECRET_NAMES.iter().any(|secret| name.contains(secret))
                && !ALLOWED_SECRETS
                    .iter()
                    .any(|(owner, field, _)| item.ident == owner && name == *field)
            {
                violations.push(Violation {
                    file: file.to_string(),
                    item: format!("{}.{name}", item.ident),
                    rule: PROPS_NO_SECRETS,
                    fix: "props reach the browser; leave the field out; see .ai/rules/props.md".to_string(),
                });
            }
        }
    }
    violations
}

/// Checks one file under `src/http/handlers/api/`: binding a model from the URL answers 403 for
/// another user's record and 404 for a missing one, which tells a client which ids exist.
pub fn api_handlers(file: &str, source: &str, models: &[String]) -> Vec<Violation> {
    let Ok(parsed) = syn::parse_file(source) else {
        return Vec::new();
    };
    let mut violations = Vec::new();
    for item in &parsed.items {
        let Item::Fn(function) = item else { continue };
        for input in &function.sig.inputs {
            let syn::FnArg::Typed(input) = input else { continue };
            let Type::Path(ty) = input.ty.as_ref() else { continue };
            let Some(model) = ty
                .path
                .segments
                .last()
                .filter(|last| models.iter().any(|model| last.ident == model))
            else {
                continue;
            };
            violations.push(Violation {
                file: file.to_string(),
                item: format!("{}: {}", function.sig.ident, model.ident),
                rule: API_SCOPES_RECORDS,
                fix: "take `Params<Uuid>` and find the record among the actor's own, as RevokeApiTokenAction does; \
                      see .ai/rules/api.md"
                    .to_string(),
            });
        }
    }
    violations
}

struct TypeNames(Vec<String>);

impl<'ast> Visit<'ast> for TypeNames {
    fn visit_type_path(&mut self, ty: &'ast TypePath) {
        self.0
            .extend(ty.path.segments.iter().map(|segment| segment.ident.to_string()));
        visit::visit_type_path(self, ty);
    }
}

/// Checks that every `impl DomainError for T` in `errors` (each `(file, source)`) is registered in
/// `app`, the source of src/app.rs. An unregistered error renders as a 500.
pub fn registered_errors(errors: &[(String, String)], app: &str) -> Vec<Violation> {
    let mut registered = Registered(Vec::new());
    if let Ok(app) = syn::parse_file(app) {
        registered.visit_file(&app);
    }
    let mut violations = Vec::new();
    for (file, source) in errors {
        let Ok(parsed) = syn::parse_file(source) else { continue };
        for item in &parsed.items {
            let Item::Impl(block) = item else { continue };
            let Some((trait_path, _)) = &block.trait_ else {
                continue;
            };
            if trait_path
                .segments
                .last()
                .is_none_or(|segment| segment.ident != "DomainError")
            {
                continue;
            }
            let Type::Path(ty) = block.self_ty.as_ref() else {
                continue;
            };
            let Some(name) = ty.path.segments.last().map(|segment| segment.ident.to_string()) else {
                continue;
            };
            if !registered.0.contains(&name) {
                violations.push(Violation {
                    file: file.clone(),
                    item: name.clone(),
                    rule: ERRORS_RENDERED,
                    fix: format!(
                        "add `errors.render(domain_error::<{name}>);` to `.with_errors(..)` in src/app.rs; see \
                         .ai/rules/domain.md"
                    ),
                });
            }
        }
    }
    violations
}

/// The `T` of every `domain_error::<T>` path.
struct Registered(Vec<String>);

impl<'ast> Visit<'ast> for Registered {
    fn visit_expr_path(&mut self, expr: &'ast ExprPath) {
        if let Some(segment) = expr.path.segments.last()
            && segment.ident == "domain_error"
            && let PathArguments::AngleBracketed(arguments) = &segment.arguments
        {
            for argument in &arguments.args {
                if let GenericArgument::Type(Type::Path(ty)) = argument {
                    self.0
                        .extend(ty.path.segments.last().map(|segment| segment.ident.to_string()));
                }
            }
        }
        visit::visit_expr_path(self, expr);
    }
}

/// Checks that `rules`, the feature's rule file, names in backticks every public Action and Query
/// struct and every error variant of the feature's `files` (each `(file, source)`).
pub fn rule_file(feature: &str, files: &[(String, String)], rule_file: &str, rules: &str) -> Vec<Violation> {
    let mut names = Vec::new();
    for (file, source) in files {
        let Ok(parsed) = syn::parse_file(source) else { continue };
        for item in &parsed.items {
            match item {
                Item::Struct(item)
                    if matches!(item.vis, Visibility::Public(_))
                        && ["Action", "Query"]
                            .iter()
                            .any(|suffix| item.ident.to_string().ends_with(suffix)) =>
                {
                    names.push(item.ident.to_string());
                }
                Item::Enum(item) if file.ends_with("/errors.rs") => {
                    names.extend(item.variants.iter().map(|variant| variant.ident.to_string()));
                }
                _ => {}
            }
        }
    }
    names
        .into_iter()
        .filter(|name| !rules.contains(&format!("`{name}`")))
        .map(|name| Violation {
            file: rule_file.to_string(),
            item: name.clone(),
            rule: RULE_FILE_COMPLETE,
            fix: format!(
                "name `{name}` in {rule_file} (the {feature} feature's Actions, Queries, or invariants); see \
                 .ai/rules/features/access-control.md"
            ),
        })
        .collect()
}
