use app::models::{PersonalAccessToken, User};
use taoh::testing::prelude::*;

#[taoh::test]
async fn users_can_update_profile_change_password_and_manage_tokens(app: Application) -> taoh::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/api/auth/profile")
        .acting_as(&user)
        .header("accept", "application/json")
        .json(json!({
            "name": "Budi Santoso",
            "email": "budi@example.com"
        }))
        .await
        .assert_ok()
        .assert_json_path("user.name", "Budi Santoso")
        .assert_json_path("user.email", "budi@example.com");

    app.put("/api/auth/password")
        .acting_as(&user)
        .header("accept", "application/json")
        .json(json!({
            "current_password": "wrong-password",
            "password": "new-secret-password",
            "password_confirmation": "new-secret-password"
        }))
        .await
        .assert_unprocessable();

    app.put("/api/auth/password")
        .acting_as(&user)
        .header("accept", "application/json")
        .json(json!({
            "current_password": "password",
            "password": "new-secret-password",
            "password_confirmation": "new-secret-password"
        }))
        .await
        .assert_ok()
        .assert_json_path("updated", true);

    let created = app
        .post("/api/auth/tokens")
        .acting_as(&user)
        .header("accept", "application/json")
        .json(json!({
            "name": "mobile-cli",
            "abilities": ["read", "write"]
        }))
        .await;
    created.assert_created();
    let body: serde_json::Value = created.json();
    let plain = body["plainTextToken"].as_str().expect("plainTextToken string");
    let token_id = body["id"].as_u64().expect("token id");

    assert!(PersonalAccessToken::find_by_plain_text(plain).await?.is_some());

    app.get("/api/auth/tokens")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("0.name", "mobile-cli");

    app.delete(format!("/api/auth/tokens/{token_id}"))
        .acting_as(&user)
        .await
        .assert_no_content();

    assert!(PersonalAccessToken::find_by_plain_text(plain).await?.is_none());

    Ok(())
}
