use std::future::Future;
use std::pin::Pin;

use laravel::str::Uuid;
use laravel::validation::{InvalidInput, Validate, ValidationError};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use super::confirmation::{self, CONFIRMATION_TOKEN};
use super::{Guest, Member};

/// What calling a tool does to the world, which its annotations tell the AI client.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    /// Changes nothing.
    Reads,
    /// A harmless change, made at once.
    Writes,
    /// Costs money, cannot be undone, or affects someone else: asks for confirmation first.
    Consequential,
}

/// One thing an AI client can do. The server runs `authorize`, then validates the input, then asks
/// for confirmation when the effect needs it, then `handle`.
pub trait Tool: Send + Sync + 'static {
    type Caller: Sync;
    type Input: DeserializeOwned + Validate + Send + Sync;
    type Output: Serialize;

    const NAME: &'static str;
    const TITLE: &'static str;
    const DESCRIPTION: &'static str;
    const EFFECT: Effect;

    /// The arguments' JSON Schema `properties`; list the ones a client must send in `REQUIRED`.
    fn input() -> Value;
    const REQUIRED: &'static [&'static str] = &[];

    /// The JSON Schema `properties` of the result: every field of `Output`.
    fn output() -> Value;

    fn authorize(caller: &Self::Caller) -> impl Future<Output = laravel::Result<()>> + Send;

    /// What a consequential call will do, for the user to approve; `None` when this one call is
    /// harmless. By default every call asks.
    fn summary(
        _caller: &Self::Caller,
        _input: &Self::Input,
    ) -> impl Future<Output = laravel::Result<Option<String>>> + Send {
        async { Ok(Some(format!("{}: {}", Self::TITLE, Self::DESCRIPTION))) }
    }

    fn handle(caller: &Self::Caller, input: Self::Input) -> impl Future<Output = laravel::Result<Self::Output>> + Send;
}

pub(super) type Running<'a, T = Value> = Pin<Box<dyn Future<Output = laravel::Result<T>> + Send + 'a>>;

/// A tool in a server's list.
pub struct Registered<C: 'static> {
    pub name: &'static str,
    pub effect: Effect,
    pub definition: fn() -> Value,
    pub(super) call: for<'a> fn(&'a C, Option<Uuid>, Value) -> Running<'a>,
}

impl Registered<Member> {
    pub const fn signed_in<T: Tool<Caller = Member>>() -> Self {
        Self::of::<T>()
    }
}

impl Registered<Guest> {
    /// Refuses, when compiling, a public tool that is not read-only.
    pub const fn public<T: Tool<Caller = Guest>>() -> Self {
        const {
            assert!(
                matches!(T::EFFECT, Effect::Reads),
                "a public tool only reads; see .ai/rules/mcp.md"
            );
        }
        Self::of::<T>()
    }
}

impl<C: Sync + 'static> Registered<C> {
    const fn of<T: Tool<Caller = C>>() -> Self {
        Self {
            name: T::NAME,
            effect: T::EFFECT,
            definition: definition::<T>,
            call: |caller, owner, arguments| Box::pin(call::<T>(caller, owner, arguments)),
        }
    }
}

fn definition<T: Tool>() -> Value {
    let consequential = T::EFFECT == Effect::Consequential;
    let mut input = T::input();
    let mut output = T::output();
    if consequential {
        input[CONFIRMATION_TOKEN] = json!({
            "type": "string",
            "description": "The confirmation_token from the summary, sent only after the user agrees.",
        });
        confirmation::describe(&mut output);
    }
    json!({
        "name": T::NAME,
        "title": T::TITLE,
        "description": T::DESCRIPTION,
        "inputSchema": { "type": "object", "properties": input, "required": T::REQUIRED },
        "outputSchema": { "type": "object", "properties": output },
        "annotations": {
            "title": T::TITLE,
            "readOnlyHint": T::EFFECT == Effect::Reads,
            "destructiveHint": consequential,
            "openWorldHint": false,
        },
    })
}

async fn call<T: Tool>(caller: &T::Caller, owner: Option<Uuid>, mut arguments: Value) -> laravel::Result<Value> {
    T::authorize(caller).await?;

    let token = arguments
        .as_object_mut()
        .and_then(|arguments| arguments.remove(CONFIRMATION_TOKEN));
    // The framework turns an empty string into null; without it, `required` names the field.
    if let Some(arguments) = arguments.as_object_mut() {
        arguments.retain(|_, value| !value.is_null());
    }
    let input: T::Input = serde_json::from_value(arguments.clone())
        .map_err(|error| InvalidInput::new().with("arguments", error.to_string()))?;
    input.validate().await.map_err(|error| match error {
        ValidationError::Invalid(invalid) => invalid.into(),
        ValidationError::Failed(error) => error,
    })?;

    let act = async || Ok(serde_json::to_value(T::handle(caller, input).await?)?);
    if T::EFFECT != Effect::Consequential {
        return act().await;
    }
    match token {
        Some(token) => confirmation::redeem(T::NAME, owner, &arguments, &token, act).await,
        None => {
            let input: T::Input = serde_json::from_value(arguments.clone())?;
            match T::summary(caller, &input).await? {
                Some(summary) => confirmation::request(T::NAME, owner, arguments, summary).await,
                None => act().await,
            }
        }
    }
}
