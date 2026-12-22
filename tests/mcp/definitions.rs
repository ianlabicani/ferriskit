use app::http::mcp::{APP, Effect, PUBLIC};
use serde_json::Value;

/// Every tool of both servers: its name, effect, and definition.
fn tools() -> Vec<(&'static str, Effect, Value)> {
    let app = APP
        .tools
        .iter()
        .map(|tool| (tool.name, tool.effect, (tool.definition)()));
    let public = PUBLIC
        .tools
        .iter()
        .map(|tool| (tool.name, tool.effect, (tool.definition)()));
    app.chain(public).collect()
}

#[test]
fn every_tool_has_a_unique_snake_case_name_and_describes_itself() {
    let mut names: Vec<_> = tools().iter().map(|(name, ..)| *name).collect();
    let count = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), count, "two tools share a name, or one is on both servers");

    for (name, _, definition) in tools() {
        assert!(name.chars().all(|c| c.is_ascii_lowercase() || c == '_'), "{name}");
        assert!(!definition["title"].as_str().unwrap().is_empty(), "{name}");
        assert!(!definition["description"].as_str().unwrap().is_empty(), "{name}");
        let inputs = &definition["inputSchema"];
        for required in inputs["required"].as_array().unwrap() {
            assert!(
                !inputs["properties"][required.as_str().unwrap()].is_null(),
                "{name}: {required}"
            );
        }
        assert_ne!(
            definition["outputSchema"]["properties"],
            serde_json::json!({}),
            "{name}"
        );
    }
}

#[test]
fn only_a_consequential_tool_is_marked_destructive_and_takes_a_confirmation_token() {
    for (name, effect, definition) in tools() {
        let consequential = effect == Effect::Consequential;
        let hints = &definition["annotations"];
        assert_eq!(hints["readOnlyHint"], effect == Effect::Reads, "{name}");
        assert_eq!(hints["destructiveHint"], consequential, "{name}");
        let token = &definition["inputSchema"]["properties"]["confirmation_token"];
        assert_eq!(!token.is_null(), consequential, "{name}");
        if consequential {
            assert!(
                definition["description"].as_str().unwrap().contains("confirmation"),
                "{name}"
            );
        }
    }
}
