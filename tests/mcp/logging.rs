//! A change is logged with the channel it came through, whichever caller made it.

use std::fmt::Debug;
use std::sync::{Arc, Mutex};

use app::features::access_control::SystemPermission::ManageRoles;
use laravel::testing::prelude::*;
use serde_json::json;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

use crate::support::{member, ok};

/// Keeps each message with the channel in the request's context, which the framework's logger adds
/// to the line.
#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<Line>>>);

type Line = (String, Option<String>);

struct Message(String);

impl Visit for Message {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        if field.name() == "message" {
            self.0 = format!("{value:?}");
        }
    }
}

impl Subscriber for Lines {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.target().starts_with("app::features")
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}
    fn record_follows_from(&self, _: &Id, _: &Id) {}
    fn enter(&self, _: &Id) {}
    fn exit(&self, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut message = Message(String::new());
        event.record(&mut message);
        self.0
            .lock()
            .unwrap()
            .push((message.0, laravel::context::get("channel")));
    }
}

#[laravel::test]
async fn a_change_is_logged_with_its_channel(app: Application) -> laravel::Result<()> {
    let (user, token) = member(&[ManageRoles]).await?;
    let lines = Lines::default();
    let _logging = tracing::subscriber::set_default(lines.clone());

    ok(&app, &token, "create_role", json!({ "name": "from-mcp" })).await;
    app.post("/settings/roles")
        .acting_as(&user)
        .form([("name", "from-web")])
        .await
        .assert_redirect();

    let created = |channel: &str| ("Role created".to_string(), Some(channel.to_string()));
    assert_eq!(*lines.0.lock().unwrap(), [created("mcp"), created("web")]);
    Ok(())
}
