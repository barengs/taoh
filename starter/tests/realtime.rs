use app::http::handlers::notifications;
use app::models::User;
use app::plugins::RealtimeHub;
use serde_json::json;
use taoh::testing::prelude::*;

#[taoh::test]
async fn realtime_hub_delivers_user_scoped_events_and_notification_push(app: Application) -> taoh::Result<()> {
    // Guest cannot open SSE stream or ping
    app.get("/api/realtime/stream").await.assert_status(401);

    let user = User::factory().create().await?;
    let hub = app.resolve::<RealtimeHub>().await;
    let mut rx = hub.subscribe();

    // Ping endpoint pushes a user-scoped SSE event
    app.post("/api/realtime/ping")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("sent", true);

    let ping_event = rx.recv().await.expect("ping event delivered");
    assert_eq!(ping_event.event, "realtime.ping");
    assert_eq!(ping_event.target_user_id, Some(user.id));

    // In-app notification automatically pushes `notification.created` to the same user
    notifications::notify(user.id, "Tugas Baru", "Ada pembaruan penting.", Some("/dashboard")).await?;

    let notif_event = rx.recv().await.expect("notification event delivered");
    assert_eq!(notif_event.event, "notification.created");
    assert_eq!(notif_event.target_user_id, Some(user.id));
    assert_eq!(notif_event.payload["title"], json!("Tugas Baru"));

    Ok(())
}
