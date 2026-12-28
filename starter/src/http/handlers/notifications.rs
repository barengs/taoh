use serde::Serialize;
use serde_json::json;
use taoh::auth::Authenticated;
use taoh::db::{self, col, values};
use taoh::http::StatusCode;
use taoh::prelude::*;
use taoh::routing::Params;
use taoh::time::Timestamp;

use crate::models::User;
use crate::plugins::realtime;

#[derive(Debug, Clone, Serialize, db::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct NotificationItem {
    pub id: i64,
    pub title: String,
    pub body: String,
    pub action_url: Option<String>,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationsPayload {
    pub unread_count: usize,
    pub items: Vec<NotificationItem>,
}

/// Persists an in-app notification for `user_id`.
pub async fn notify(
    user_id: u64,
    title: impl AsRef<str>,
    body: impl AsRef<str>,
    action_url: Option<&str>,
) -> taoh::Result<()> {
    let now = taoh::now();
    db::table("notifications")
        .insert(values! {
            user_id: user_id as i64,
            title: title.as_ref(),
            body: body.as_ref(),
            action_url: action_url,
            created_at: &now,
            updated_at: &now,
        })
        .await?;

    realtime::broadcast_to_user(
        user_id,
        "notification.created",
        json!({
            "title": title.as_ref(),
            "body": body.as_ref(),
            "actionUrl": action_url,
        }),
    )
    .await;

    Ok(())
}

pub async fn index(Authenticated(user): Authenticated<User>) -> taoh::Result<Json<NotificationsPayload>> {
    let mut items = db::table("notifications")
        .select(["id", "title", "body", "action_url", "read_at", "created_at"])
        .filter(col("user_id").eq(user.id as i64))
        .order_by("id")
        .limit(50)
        .get::<NotificationItem>()
        .await?;
    items.reverse();

    let unread_count = items.iter().filter(|item| item.read_at.is_none()).count();

    Ok(Json(NotificationsPayload { unread_count, items }))
}

pub async fn mark_read(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
) -> taoh::Result<Response> {
    let now = taoh::now();

    db::table("notifications")
        .filter(col("id").eq(id))
        .filter(col("user_id").eq(user.id as i64))
        .update(values! {
            read_at: &now,
            updated_at: &now,
        })
        .await?;

    Ok(StatusCode::NO_CONTENT.into_response())
}

pub async fn mark_all_read(Authenticated(user): Authenticated<User>) -> taoh::Result<Response> {
    let now = taoh::now();

    db::table("notifications")
        .filter(col("user_id").eq(user.id as i64))
        .filter(col("read_at").is_null())
        .update(values! {
            read_at: &now,
            updated_at: &now,
        })
        .await?;

    Ok(StatusCode::NO_CONTENT.into_response())
}
