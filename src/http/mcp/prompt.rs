use std::future::Future;

use serde_json::{Value, json};

use super::Member;
use super::resource::allowed;
use super::tool::Running;

/// A task the user picks in their AI client, such as from its slash commands. It is only text: what
/// the assistant then does goes through the tools and resources, and their rules.
pub trait Prompt: Send + Sync + 'static {
    type Caller: Sync;

    const NAME: &'static str;
    const TITLE: &'static str;
    const DESCRIPTION: &'static str;
    /// What the user asks the assistant to do.
    const TEXT: &'static str;

    /// Whether the caller could follow it: the rules of what `TEXT` names.
    fn authorize(caller: &Self::Caller) -> impl Future<Output = laravel::Result<()>> + Send;
}

/// A prompt in a server's list.
pub struct Offered<C: 'static> {
    name: &'static str,
    title: &'static str,
    description: &'static str,
    text: &'static str,
    authorize: for<'a> fn(&'a C) -> Running<'a, ()>,
}

impl Offered<Member> {
    pub const fn signed_in<P: Prompt<Caller = Member>>() -> Self {
        Self {
            name: P::NAME,
            title: P::TITLE,
            description: P::DESCRIPTION,
            text: P::TEXT,
            authorize: |caller| Box::pin(P::authorize(caller)),
        }
    }
}

/// The prompts the caller could follow.
pub(super) async fn list<C>(prompts: &[Offered<C>], caller: &C) -> laravel::Result<Value> {
    let mut listed = Vec::new();
    for prompt in prompts {
        if allowed((prompt.authorize)(caller).await)? {
            listed.push(json!({ "name": prompt.name, "title": prompt.title, "description": prompt.description }));
        }
    }
    Ok(json!({ "prompts": listed }))
}

/// The prompt's message, or `None` when there is no prompt of that name.
pub(super) async fn get<C>(prompts: &[Offered<C>], caller: &C, name: &str) -> laravel::Result<Option<Value>> {
    let Some(prompt) = prompts.iter().find(|prompt| prompt.name == name) else {
        return Ok(None);
    };
    (prompt.authorize)(caller).await?;
    Ok(Some(json!({
        "description": prompt.description,
        "messages": [{ "role": "user", "content": { "type": "text", "text": prompt.text } }],
    })))
}
