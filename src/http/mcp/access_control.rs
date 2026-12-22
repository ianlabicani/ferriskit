//! Roles, permissions, and who holds them. The canonical tools; see `.ai/rules/mcp.md`.

use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::Validate;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Effect, Member, Tool};
use crate::features::access_control::{
    AssignablePermissionListQuery, AssignableRoleListQuery, CreateRoleAction, DeleteRoleAction, Permission,
    PermissionListQuery, PermissionPolicy, Role, RoleHolderQuery, RoleListQuery, RolePolicy, RoleQuery,
    SyncRolePermissionsAction, SyncUserRolesAction, UserRoleListQuery,
};
use crate::http::resources::mcp::{
    DeletedRole, HeldRoles, Named, PageInfo, PermissionList, PermissionRecord, RoleGrants, RoleList, RoleRecord,
    UserList, UserRecord,
};

fn id(description: &str) -> Value {
    json!({ "type": "string", "format": "uuid", "description": description })
}

fn ids(description: &str) -> Value {
    json!({ "type": "array", "items": { "type": "string", "format": "uuid" }, "description": description })
}

fn page_and_search(search: &str) -> Value {
    json!({
        "page": { "type": "integer", "minimum": 1, "description": "Which page of 25 to list, from 1. Defaults to 1." },
        "search": { "type": "string", "maxLength": 100, "description": search },
    })
}

fn records(name: &str, fields: Value) -> Value {
    let page = json!({ "type": "integer" });
    json!({
        name: { "type": "array", "items": { "type": "object", "properties": fields } },
        "pagination": {
            "type": "object",
            "description": "Which page this is, and how many there are. Ask for the next with page.",
            "properties": { "current_page": page, "last_page": page, "total": page },
        },
    })
}

fn named_list() -> Value {
    json!({
        "type": "array",
        "items": { "type": "object", "properties": { "id": { "type": "string" }, "name": { "type": "string" } } },
    })
}

/// "a, b", or "none".
fn names<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let names: Vec<&str> = names.collect();
    if names.is_empty() {
        "none".to_string()
    } else {
        names.join(", ")
    }
}

#[derive(Deserialize, Validate)]
pub struct ListInput {
    #[validate(min_value(1))]
    page: Option<u64>,
    #[validate(max_length(100))]
    search: Option<String>,
}

pub struct ListRoles;

impl Tool for ListRoles {
    type Caller = Member;
    type Input = ListInput;
    type Output = RoleList;

    const NAME: &'static str = "list_roles";
    const TITLE: &'static str = "List roles";
    const DESCRIPTION: &'static str = "List the roles, 25 to a page, with how many permissions and users each has. \
        Requires permission to view roles.";
    const EFFECT: Effect = Effect::Reads;

    fn input() -> Value {
        page_and_search("Optional text matching a role name.")
    }

    fn output() -> Value {
        records(
            "roles",
            json!({
                "id": { "type": "string" },
                "name": { "type": "string" },
                "is_protected": { "type": "boolean", "description": "A system role that cannot be renamed or deleted." },
                "permissions_count": { "type": "integer" },
                "users_count": { "type": "integer" },
            }),
        )
    }

    async fn authorize(caller: &Member) -> laravel::Result<()> {
        caller.actor.user().authorize(RolePolicy::view_any, ()).await
    }

    async fn handle(_: &Member, input: ListInput) -> laravel::Result<RoleList> {
        let roles = RoleListQuery
            .handle(input.search.as_deref(), input.page.or(Some(1)))
            .await?;
        Ok(RoleList {
            roles: roles.items().iter().map(RoleRecord::from).collect(),
            pagination: PageInfo::from(&roles),
        })
    }
}

pub struct ListPermissions;

impl Tool for ListPermissions {
    type Caller = Member;
    type Input = ListInput;
    type Output = PermissionList;

    const NAME: &'static str = "list_permissions";
    const TITLE: &'static str = "List permissions";
    const DESCRIPTION: &'static str = "List permissions, 25 to a page, with how many roles grant each. Requires \
        permission to manage permissions.";
    const EFFECT: Effect = Effect::Reads;

    fn input() -> Value {
        page_and_search("Optional text matching a permission name.")
    }

    fn output() -> Value {
        records(
            "permissions",
            json!({
                "id": { "type": "string" },
                "name": { "type": "string" },
                "is_protected": { "type": "boolean", "description": "A system permission that cannot be renamed or deleted." },
                "roles_count": { "type": "integer" },
            }),
        )
    }

    async fn authorize(caller: &Member) -> laravel::Result<()> {
        caller.actor.user().authorize(PermissionPolicy::view_any, ()).await
    }

    async fn handle(_: &Member, input: ListInput) -> laravel::Result<PermissionList> {
        let permissions = PermissionListQuery
            .handle(input.search.as_deref(), input.page.or(Some(1)))
            .await?;
        Ok(PermissionList {
            permissions: permissions.items().iter().map(PermissionRecord::from).collect(),
            pagination: PageInfo::from(&permissions),
        })
    }
}

#[derive(Deserialize, Validate)]
pub struct ListUsersInput {
    #[validate(min_value(1))]
    page: Option<u64>,
    #[validate(max_length(100))]
    search: Option<String>,
    role_id: Option<Uuid>,
}

pub struct ListUsers;

impl Tool for ListUsers {
    type Caller = Member;
    type Input = ListUsersInput;
    type Output = UserList;

    const NAME: &'static str = "list_users";
    const TITLE: &'static str = "List users";
    const DESCRIPTION: &'static str = "List users, 25 to a page, with whether their email is verified and the roles they \
        hold. Requires permission to assign roles.";
    const EFFECT: Effect = Effect::Reads;

    fn input() -> Value {
        let mut input = page_and_search("Optional text matching a user's name or email.");
        input["role_id"] = id("Optional id of a role from list_roles, to list only the users holding it.");
        input
    }

    fn output() -> Value {
        records(
            "users",
            json!({
                "id": { "type": "string" },
                "name": { "type": "string" },
                "email": { "type": "string" },
                "email_verified": { "type": "boolean" },
                "is_protected": { "type": "boolean" },
                "roles": named_list(),
            }),
        )
    }

    async fn authorize(caller: &Member) -> laravel::Result<()> {
        caller.actor.user().authorize(RolePolicy::assign_to_users, ()).await
    }

    async fn handle(_: &Member, input: ListUsersInput) -> laravel::Result<UserList> {
        let users = UserRoleListQuery
            .handle(input.search.as_deref(), input.role_id, input.page.or(Some(1)))
            .await?
            .users;
        Ok(UserList {
            users: users.items().iter().map(UserRecord::from).collect(),
            pagination: PageInfo::from(&users),
        })
    }
}

#[derive(Deserialize, Validate)]
pub struct CreateRoleInput {
    #[serde(default)]
    #[validate(required, max_length(255), unique(Role::name))]
    name: String,
}

pub struct CreateRole;

impl Tool for CreateRole {
    type Caller = Member;
    type Input = CreateRoleInput;
    type Output = Named;

    const NAME: &'static str = "create_role";
    const TITLE: &'static str = "Create role";
    const DESCRIPTION: &'static str = "Create a new role with no permissions. Requires permission to manage roles.";
    const EFFECT: Effect = Effect::Writes;
    const REQUIRED: &'static [&'static str] = &["name"];

    fn input() -> Value {
        json!({ "name": { "type": "string", "description": "A name no other role has, for example \"project-reviewer\"." } })
    }

    fn output() -> Value {
        json!({ "id": { "type": "string" }, "name": { "type": "string" } })
    }

    async fn authorize(caller: &Member) -> laravel::Result<()> {
        caller.actor.user().authorize(RolePolicy::create, ()).await
    }

    async fn handle(_: &Member, input: CreateRoleInput) -> laravel::Result<Named> {
        Ok(Named::from(&CreateRoleAction.handle(&input.name).await?))
    }
}

#[derive(Deserialize, Validate)]
pub struct DeleteRoleInput {
    role_id: Uuid,
}

pub struct DeleteRole;

impl Tool for DeleteRole {
    type Caller = Member;
    type Input = DeleteRoleInput;
    type Output = DeletedRole;

    const NAME: &'static str = "delete_role";
    const TITLE: &'static str = "Delete role";
    const DESCRIPTION: &'static str = "Permanently delete a role that is neither protected nor assigned to any user. Asks \
        for confirmation first. Requires permission to manage roles.";
    const EFFECT: Effect = Effect::Consequential;
    const REQUIRED: &'static [&'static str] = &["role_id"];

    fn input() -> Value {
        json!({ "role_id": id("The id of the role to delete, from list_roles.") })
    }

    fn output() -> Value {
        json!({ "deleted_role_id": { "type": "string" }, "deleted_role_name": { "type": "string" } })
    }

    async fn authorize(caller: &Member) -> laravel::Result<()> {
        caller.actor.user().authorize(RolePolicy::delete, ()).await
    }

    async fn summary(_: &Member, input: &DeleteRoleInput) -> laravel::Result<Option<String>> {
        let role = RoleQuery.handle(input.role_id).await?;
        Ok(Some(format!("Permanently delete the role \"{}\".", role.name)))
    }

    async fn handle(_: &Member, input: DeleteRoleInput) -> laravel::Result<DeletedRole> {
        let role = RoleQuery.handle(input.role_id).await?;
        let deleted = DeletedRole {
            deleted_role_id: role.id,
            deleted_role_name: role.name.clone(),
        };
        DeleteRoleAction.handle(role).await?;
        Ok(deleted)
    }
}

#[derive(Deserialize, Validate)]
pub struct SyncUserRolesInput {
    user_id: Uuid,
    #[validate(present, bail, max_items(100), distinct, each(exists(Role::id)))]
    role_ids: Vec<Uuid>,
}

pub struct SyncUserRoles;

impl Tool for SyncUserRoles {
    type Caller = Member;
    type Input = SyncUserRolesInput;
    type Output = HeldRoles;

    const NAME: &'static str = "sync_user_roles";
    const TITLE: &'static str = "Sync user roles";
    const DESCRIPTION: &'static str = "Replace the roles a user holds with exactly the given role_ids. Asks for \
        confirmation first. Requires permission to assign roles.";
    const EFFECT: Effect = Effect::Consequential;
    const REQUIRED: &'static [&'static str] = &["user_id", "role_ids"];

    fn input() -> Value {
        json!({
            "user_id": id("The id of the user to update, from list_users."),
            "role_ids": ids("Every role the user should hold, from list_roles; [] removes them all."),
        })
    }

    fn output() -> Value {
        json!({ "user_id": { "type": "string" }, "user_name": { "type": "string" }, "roles": named_list() })
    }

    async fn authorize(caller: &Member) -> laravel::Result<()> {
        caller.actor.user().authorize(RolePolicy::assign_to_users, ()).await
    }

    async fn summary(_: &Member, input: &SyncUserRolesInput) -> laravel::Result<Option<String>> {
        let user = RoleHolderQuery.handle(input.user_id).await?;
        let roles = chosen_roles(&input.role_ids).await?;
        let roles = names(roles.iter().map(|role| role.name.as_str()));
        Ok(Some(format!(
            "Set the roles of {} ({}) to: {roles}.",
            user.name, user.email
        )))
    }

    async fn handle(caller: &Member, input: SyncUserRolesInput) -> laravel::Result<HeldRoles> {
        let user = RoleHolderQuery.handle(input.user_id).await?;
        SyncUserRolesAction
            .handle(&caller.actor, &user, &input.role_ids)
            .await?;
        Ok(HeldRoles {
            user_id: user.id,
            user_name: user.name.clone(),
            roles: chosen_roles(&input.role_ids).await?.iter().map(Named::from).collect(),
        })
    }
}

async fn chosen_roles(ids: &[Uuid]) -> laravel::Result<Vec<Role>> {
    let mut roles = AssignableRoleListQuery.handle().await?;
    roles.retain(|role| ids.contains(&role.id));
    Ok(roles)
}

#[derive(Deserialize, Validate)]
pub struct SyncRolePermissionsInput {
    role_id: Uuid,
    #[validate(present, bail, max_items(200), distinct, each(exists(Permission::id)))]
    permission_ids: Vec<Uuid>,
}

pub struct SyncRolePermissions;

impl Tool for SyncRolePermissions {
    type Caller = Member;
    type Input = SyncRolePermissionsInput;
    type Output = RoleGrants;

    const NAME: &'static str = "sync_role_permissions";
    const TITLE: &'static str = "Sync role permissions";
    const DESCRIPTION: &'static str = "Replace the permissions a role grants with exactly the given permission_ids; a \
        protected role always keeps its protected permissions. Asks for confirmation first. Requires permission to \
        assign permissions.";
    const EFFECT: Effect = Effect::Consequential;
    const REQUIRED: &'static [&'static str] = &["role_id", "permission_ids"];

    fn input() -> Value {
        json!({
            "role_id": id("The id of the role to update, from list_roles."),
            "permission_ids": ids("Every permission the role should grant, from list_permissions; [] removes them all."),
        })
    }

    fn output() -> Value {
        json!({ "role_id": { "type": "string" }, "role_name": { "type": "string" }, "permissions": named_list() })
    }

    async fn authorize(caller: &Member) -> laravel::Result<()> {
        caller.actor.user().authorize(RolePolicy::assign_permissions, ()).await
    }

    async fn summary(_: &Member, input: &SyncRolePermissionsInput) -> laravel::Result<Option<String>> {
        let role = RoleQuery.handle(input.role_id).await?;
        let permissions = AssignablePermissionListQuery.handle(&role).await?.assignable;
        let chosen = permissions
            .iter()
            .filter(|permission| input.permission_ids.contains(&permission.id));
        let chosen = names(chosen.map(|permission| permission.name.as_str()));
        Ok(Some(format!(
            "Set the permissions of the role \"{}\" to: {chosen}.",
            role.name
        )))
    }

    async fn handle(_: &Member, input: SyncRolePermissionsInput) -> laravel::Result<RoleGrants> {
        let role = RoleQuery.handle(input.role_id).await?;
        SyncRolePermissionsAction.handle(&role, &input.permission_ids).await?;
        let now = AssignablePermissionListQuery.handle(&role).await?;
        Ok(RoleGrants {
            role_id: role.id,
            role_name: role.name.clone(),
            permissions: now
                .assignable
                .iter()
                .filter(|permission| now.granted.contains(&permission.id))
                .map(Named::from)
                .collect(),
        })
    }
}
