//! The confirmation a consequential tool asks for: the first call returns a summary and a token and
//! changes nothing; the call with the token acts. The human gate is the AI client's own approval
//! prompt for destructive tools; this proves the model saw the summary.

use laravel::cache;
use laravel::prelude::*;
use laravel::str::{self, Uuid};
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const CONFIRMATION_TOKEN: &str = "confirmation_token";
const MINUTES: i64 = 10;

/// What a token stands for. It lives in the cache, which every worker must share: `database` or
/// `redis`, not `memory`, once the app runs on more than one server.
#[derive(Serialize, Deserialize)]
struct Pending {
    tool: String,
    owner: Option<Uuid>,
    arguments: Value,
    /// The first result, so repeating a confirmed call returns it instead of acting twice.
    result: Option<Value>,
}

/// Adds the fields of an unconfirmed answer to a tool's output schema.
pub fn describe(output: &mut Value) {
    output["confirmed"] = json!({ "type": "boolean", "description": "False while the change waits for confirmation." });
    output["summary"] = json!({ "type": "string", "description": "What the change will do, to show the user." });
    output[CONFIRMATION_TOKEN] = json!({ "type": "string", "description": "Send this back after the user agrees." });
    output["expires_in_minutes"] = json!({ "type": "integer" });
}

pub async fn request(tool: &str, owner: Option<Uuid>, arguments: Value, summary: String) -> laravel::Result<Value> {
    let token = str::uuid();
    let pending = Pending {
        tool: tool.to_string(),
        owner,
        arguments,
        result: None,
    };
    cache::put(&key(token), &pending, MINUTES.minutes()).await?;

    Ok(json!({
        "confirmed": false,
        "summary": summary,
        CONFIRMATION_TOKEN: token,
        "expires_in_minutes": MINUTES,
    }))
}

/// Acts once for a token issued to this owner, for this tool and exactly these arguments.
pub async fn redeem(
    tool: &str,
    owner: Option<Uuid>,
    arguments: &Value,
    token: &Value,
    act: impl AsyncFnOnce() -> laravel::Result<Value>,
) -> laravel::Result<Value> {
    let Some(token) = token.as_str().and_then(|token| token.parse::<Uuid>().ok()) else {
        return refuse();
    };
    let key = key(token);
    let lock = cache::lock(&format!("{key}:lock"), 2.minutes())?;
    if !lock.acquire().await? {
        invalid!(confirmation_token => "This action is still being processed. Call again in a moment with the same confirmation_token.");
    }

    let answer = async {
        let pending = cache::get::<Pending>(&key)
            .await?
            .filter(|pending| pending.tool == tool && pending.owner == owner && pending.arguments == *arguments);
        let Some(mut pending) = pending else { return refuse() };
        if let Some(result) = pending.result {
            return Ok(result);
        }
        let mut result = act().await?;
        result["confirmed"] = json!(true);
        pending.result = Some(result.clone());
        cache::put(&key, &pending, MINUTES.minutes()).await?;
        Ok(result)
    }
    .await;
    lock.release().await?;
    answer
}

fn refuse() -> laravel::Result<Value> {
    invalid!(confirmation_token => "This confirmation_token is invalid, expired, or was issued for different details. Call the tool again without a token to get a new summary, show it to the user, and confirm with the new token.");
}

fn key(token: Uuid) -> String {
    format!("mcp-confirmation:{token}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_token_is_only_good_for_its_own_tool() -> laravel::Result<()> {
        let app = crate::testing::environment().create();
        app.scope(async || {
            let owner = Some(str::uuid());
            let asked = request("delete_role", owner, json!({}), "Delete it.".into()).await?;
            let token = &asked[CONFIRMATION_TOKEN];

            let other = redeem("delete_user", owner, &json!({}), token, async || Ok(json!({}))).await;
            assert!(other.is_err());

            let own = redeem("delete_role", owner, &json!({}), token, async || Ok(json!({}))).await?;
            assert_eq!(own["confirmed"], true);
            Ok(())
        })
        .await
    }
}
