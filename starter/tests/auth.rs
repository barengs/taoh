use app::models::User;
use taoh::testing::prelude::*;

#[taoh::test]
async fn users_can_register_fetch_session_and_logout(app: Application) -> taoh::Result<()> {
    app.get("/api/auth/me")
        .await
        .assert_ok()
        .assert_json_path("user", serde_json::Value::Null);

    let registered = app
        .post("/api/auth/register")
        .header("accept", "application/json")
        .json(json!({
            "name": "Siti Rahma",
            "email": "siti@example.com",
            "password": "super-secret-password",
            "password_confirmation": "super-secret-password"
        }))
        .await;
    registered
        .assert_created()
        .assert_json_path("user.name", "Siti Rahma")
        .assert_json_path("user.email", "siti@example.com");

    app.get("/api/auth/me")
        .with_cookies_from(&registered)
        .await
        .assert_ok()
        .assert_json_path("user.email", "siti@example.com");

    let logged_out = app
        .post("/api/auth/logout")
        .with_cookies_from(&registered)
        .header("accept", "application/json")
        .await;
    logged_out
        .assert_ok()
        .assert_json_path("user", serde_json::Value::Null);

    app.get("/api/auth/me")
        .with_cookies_from(&logged_out)
        .await
        .assert_ok()
        .assert_json_path("user", serde_json::Value::Null);

    Ok(())
}

#[taoh::test]
async fn login_validates_credentials_and_returns_422_on_failure(app: Application) -> taoh::Result<()> {
    let user = User::factory().create().await?;

    let failed = app
        .post("/api/auth/login")
        .header("accept", "application/json")
        .json(json!({
            "email": user.email,
            "password": "wrong-password"
        }))
        .await;
    failed.assert_unprocessable();
    let payload: serde_json::Value = failed.json();
    assert!(
        payload["errors"]["email"].is_array(),
        "expected validation errors on email, got: {payload}"
    );

    app.post("/api/auth/login")
        .header("accept", "application/json")
        .json(json!({
            "email": user.email,
            "password": "password",
            "remember": true
        }))
        .await
        .assert_ok()
        .assert_json_path("user.email", user.email);

    Ok(())
}
