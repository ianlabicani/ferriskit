//! The test `make:mcp-tool` writes, compiled as it is written. Its tool is on no server, so here
//! `confirmed` expects the call to be refused.

use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::{member, send};

async fn confirmed(app: &Application, token: &str, tool: &str, arguments: Value) -> Value {
    let params = json!({ "name": tool, "arguments": arguments });
    let answer = send(app, token, "tools/call", params).await;
    assert_eq!(answer["error"]["message"], "Unknown tool: send_invoice");
    answer
}

include!("../../src/console/stubs/mcp_test.rs");
