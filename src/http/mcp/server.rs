use laravel::errors;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::InvalidInput;
use serde_json::{Value, json};

use super::prompt::{self, Offered};
use super::resource::{self, Readable};
use super::tool::Registered;

/// The protocol versions this server speaks, newest first.
const VERSIONS: [&str; 3] = ["2025-11-25", "2025-06-18", "2025-03-26"];

const INVALID_REQUEST: i32 = -32600;
const METHOD_NOT_FOUND: i32 = -32601;
const INVALID_PARAMS: i32 = -32602;
const INTERNAL_ERROR: i32 = -32603;
const RESOURCE_NOT_FOUND: i32 = -32002;

/// An MCP server over Streamable HTTP, without sessions or server-sent events: every answer is one
/// JSON body, which the protocol allows and any number of workers can give.
pub struct Server<C: 'static> {
    pub instructions: &'static str,
    pub tools: &'static [Registered<C>],
    pub resources: &'static [Readable<C>],
    pub prompts: &'static [Offered<C>],
}

impl<C: Sync + 'static> Server<C> {
    /// Answers one JSON-RPC message. `owner` binds a confirmation to the user it was shown to.
    pub async fn answer(&self, caller: &C, owner: Option<Uuid>, message: Value) -> laravel::Result<Response> {
        let Some(method) = message["method"].as_str() else {
            return Ok(failure(&Value::Null, INVALID_REQUEST, "Send one JSON-RPC request."));
        };
        // A notification has no id and gets no answer.
        let Some(id) = message.get("id") else {
            return Ok(StatusCode::ACCEPTED.into_response());
        };
        let params = &message["params"];

        let result = match method {
            "initialize" => self.initialize(params),
            "ping" => json!({}),
            "tools/list" => {
                json!({ "tools": self.tools.iter().map(|tool| (tool.definition)()).collect::<Vec<_>>() })
            }
            "tools/call" => {
                let name = params["name"].as_str().unwrap_or_default();
                let Some(tool) = self.tools.iter().find(|tool| tool.name == name) else {
                    return Ok(failure(id, INVALID_PARAMS, &format!("Unknown tool: {name}")));
                };
                let arguments = match &params["arguments"] {
                    Value::Null => json!({}),
                    arguments => arguments.clone(),
                };
                match (tool.call)(caller, owner, arguments).await {
                    Ok(result) => json!({
                        "content": [{ "type": "text", "text": result.to_string() }],
                        "structuredContent": result,
                    }),
                    Err(error) if error.status().is_server_error() => return Ok(refusal(id, error)),
                    Err(error) => json!({
                        "content": [{ "type": "text", "text": explain(&error) }],
                        "isError": true,
                    }),
                }
            }
            "resources/list" if !self.resources.is_empty() => {
                match resource::list(self.resources, caller, params["cursor"].as_str()).await {
                    Ok(Some(page)) => page,
                    Ok(None) => return Ok(failure(id, INVALID_PARAMS, "Unknown cursor.")),
                    Err(error) => return Ok(refusal(id, error)),
                }
            }
            "resources/templates/list" if !self.resources.is_empty() => {
                json!({ "resourceTemplates": self.resources.iter().map(|each| (each.template)()).collect::<Vec<_>>() })
            }
            "resources/read" if !self.resources.is_empty() => {
                let uri = &params["uri"];
                match resource::read(self.resources, caller, uri.as_str().unwrap_or_default()).await {
                    Ok(Some(contents)) => contents,
                    Err(error) if error.status() != StatusCode::NOT_FOUND => return Ok(refusal(id, error)),
                    Ok(None) | Err(_) => return Ok(not_found(id, uri)),
                }
            }
            "prompts/list" if !self.prompts.is_empty() => match prompt::list(self.prompts, caller).await {
                Ok(prompts) => prompts,
                Err(error) => return Ok(refusal(id, error)),
            },
            "prompts/get" if !self.prompts.is_empty() => {
                let name = params["name"].as_str().unwrap_or_default();
                match prompt::get(self.prompts, caller, name).await {
                    Ok(Some(prompt)) => prompt,
                    Ok(None) => return Ok(failure(id, INVALID_PARAMS, &format!("Unknown prompt: {name}"))),
                    Err(error) => return Ok(refusal(id, error)),
                }
            }
            _ => return Ok(failure(id, METHOD_NOT_FOUND, &format!("Unknown method: {method}"))),
        };
        Ok(Json(json!({ "jsonrpc": "2.0", "id": id, "result": result })).into_response())
    }

    fn initialize(&self, params: &Value) -> Value {
        let asked = params["protocolVersion"].as_str().unwrap_or_default();
        let version = VERSIONS.into_iter().find(|version| *version == asked);
        let name = &laravel::config().app.name;
        let mut capabilities = json!({ "tools": {} });
        if !self.resources.is_empty() {
            capabilities["resources"] = json!({});
        }
        if !self.prompts.is_empty() {
            capabilities["prompts"] = json!({});
        }
        json!({
            "protocolVersion": version.unwrap_or(VERSIONS[0]),
            "capabilities": capabilities,
            "serverInfo": { "name": name, "version": env!("CARGO_PKG_VERSION") },
            "instructions": format!("{name}: {}", self.instructions),
        })
    }
}

fn failure(id: &Value, code: i32, message: &str) -> Response {
    Json(json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })).into_response()
}

/// Why a request other than a tool call could not be answered.
fn refusal(id: &Value, error: laravel::Error) -> Response {
    if error.status().is_server_error() {
        laravel::report(error);
        return failure(id, INTERNAL_ERROR, "Something went wrong on our side.");
    }
    failure(id, INVALID_REQUEST, &explain(&error))
}

fn not_found(id: &Value, uri: &Value) -> Response {
    let error = json!({ "code": RESOURCE_NOT_FOUND, "message": "Resource not found", "data": { "uri": uri } });
    Json(json!({ "jsonrpc": "2.0", "id": id, "error": error })).into_response()
}

/// Why a call was refused, in words the client can act on: `field: message` for invalid input, the
/// rule's own message for a broken business rule.
fn explain(error: &laravel::Error) -> String {
    match error.downcast_ref::<InvalidInput>() {
        Some(invalid) => invalid
            .errors()
            .iter()
            .flat_map(|(field, messages)| messages.iter().map(move |message| format!("{field}: {message}")))
            .collect::<Vec<_>>()
            .join("\n"),
        None => errors::public_message(error),
    }
}
