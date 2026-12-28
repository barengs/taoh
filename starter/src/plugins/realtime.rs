use serde::Serialize;
use serde_json::{Value, json};
use taoh::auth::{Authenticate, Authenticated};
use taoh::container::{Inject, Registrar};
use taoh::http::sse::{Event, EventStream};
use taoh::plugin::{Plugin, PluginMeta};
use taoh::prelude::*;
use tokio::sync::broadcast;

use crate::models::User;

const CHANNEL_CAPACITY: usize = 256;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RealtimeEvent {
    pub event: String,
    #[serde(skip_serializing)]
    pub target_user_id: Option<u64>,
    pub payload: Value,
    pub sent_at: String,
}

/// Application-wide in-memory broadcast hub feeding authenticated SSE streams
/// at `GET /api/realtime/stream`.
#[derive(Debug, Clone)]
pub struct RealtimeHub {
    sender: broadcast::Sender<RealtimeEvent>,
}

impl Default for RealtimeHub {
    fn default() -> Self {
        let (sender, _) = broadcast::channel(CHANNEL_CAPACITY);
        Self { sender }
    }
}

impl RealtimeHub {
    /// Publish an event visible only to `user_id`'s private SSE stream.
    pub fn publish_to_user(&self, user_id: u64, event: impl Into<String>, payload: Value) {
        let _ = self.sender.send(RealtimeEvent {
            event: event.into(),
            target_user_id: Some(user_id),
            payload,
            sent_at: taoh::now().to_string(),
        });
    }

    /// Publish a broadcast event visible to all authenticated SSE subscribers.
    pub fn publish_all(&self, event: impl Into<String>, payload: Value) {
        let _ = self.sender.send(RealtimeEvent {
            event: event.into(),
            target_user_id: None,
            payload,
            sent_at: taoh::now().to_string(),
        });
    }

    /// Subscribe to the broadcast channel.
    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<RealtimeEvent> {
        self.sender.subscribe()
    }
}

/// Convenience helper to push a real-time SSE event to a specific user.
pub async fn broadcast_to_user(user_id: u64, event: impl Into<String>, payload: Value) {
    if let Ok(hub) = taoh::resolve::<RealtimeHub>().await {
        hub.publish_to_user(user_id, event, payload);
    }
}

/// Convenience helper to push a real-time SSE event to all connected authenticated users.
pub async fn broadcast_all(event: impl Into<String>, payload: Value) {
    if let Ok(hub) = taoh::resolve::<RealtimeHub>().await {
        hub.publish_all(event, payload);
    }
}

async fn stream(Authenticated(user): Authenticated<User>, hub: Inject<RealtimeHub>) -> EventStream {
    let user_id = user.id;
    let mut rx = hub.subscribe();
    let connected_payload = json!({
        "userId": user_id,
        "channel": format!("private-users.{user_id}"),
        "serverTime": taoh::now().to_string(),
    });

    EventStream::channel(async move |sse| {
        sse.send(Event::new("connected", Json(connected_payload))).await?;

        loop {
            match rx.recv().await {
                Ok(msg) => {
                    if let Some(target) = msg.target_user_id
                        && target != user_id
                    {
                        continue;
                    }
                    let envelope = json!({
                        "event": msg.event,
                        "payload": msg.payload,
                        "sentAt": msg.sent_at,
                    });
                    sse.send(Event::new(msg.event, Json(envelope))).await?;
                }
                Err(broadcast::error::RecvError::Lagged(_)) => {}
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }

        Ok(())
    })
    .without_end_event()
}

async fn ping(Authenticated(user): Authenticated<User>, hub: Inject<RealtimeHub>) -> Response {
    hub.publish_to_user(
        user.id,
        "realtime.ping",
        json!({ "userId": user.id, "ok": true }),
    );
    Json(json!({ "sent": true })).into_response()
}

/// Built-in Server-Sent Events (SSE) real-time push plugin.
pub struct RealtimePlugin;

impl Plugin for RealtimePlugin {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "realtime",
            name: "Real-Time SSE Stream",
            version: "0.1.0",
            description: "Pushes instant user-scoped & broadcast events over SSE at /api/realtime/stream.",
        }
    }

    fn register(&self, app: &mut Registrar) {
        let _ = app.builder::<RealtimeHub>();
        app.routing().web(|route| {
            route
                .prefix("/api/realtime")
                .middleware(Authenticate)
                .group(|route| {
                    route.get("/stream", stream);
                    route.post("/ping", ping);
                });
        });
    }
}
