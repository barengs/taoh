use serde_json::{Value, json};
use taoh::Application;
use taoh::testing::prelude::*;

#[taoh::test]
async fn forgot_reset_password_email_verification_notifications_and_dev_mail(app: Application) -> taoh::Result<()> {
    // 1. Register an unverified user
    let registered = app
        .post("/api/auth/register")
        .json(json!({
            "name": "Siti Rahma",
            "email": "siti@example.com",
            "password": "secretpassword",
            "password_confirmation": "secretpassword"
        }))
        .await;
    registered.assert_status(201);

    // 2. Request email verification link (captured by DevMailPlugin in dev)
    let sent_verify = app
        .post("/api/auth/email/verification-notification")
        .with_cookies_from(&registered)
        .await;
    sent_verify.assert_status(200);

    let mailbox = app.get("/api/_taoh/dev-mail").await;
    mailbox.assert_status(200);
    let emails: Value = mailbox.json();
    let verify_text = emails[0]["textBody"].as_str().expect("verification email captured");
    let verify_token = verify_text
        .split("token=")
        .nth(1)
        .expect("token in verify url")
        .split_whitespace()
        .next()
        .unwrap();

    // 3. Verify email using the captured token
    let verified = app
        .post("/api/auth/email/verify")
        .json(json!({ "token": verify_token }))
        .await;
    verified.assert_status(200);

    // 4. Verify in-app notification was created and can be marked read
    let notifs = app.get("/api/notifications").with_cookies_from(&registered).await;
    notifs.assert_status(200);
    let notif_payload: Value = notifs.json();
    assert_eq!(notif_payload["unreadCount"], 1);

    let mark_all = app
        .post("/api/notifications/read-all")
        .with_cookies_from(&registered)
        .await;
    mark_all.assert_status(204);

    let notifs_after = app.get("/api/notifications").with_cookies_from(&registered).await;
    assert_eq!(notifs_after.json()["unreadCount"], 0);

    // 5. Forgot password -> capture token from DevMailbox -> reset password -> login
    let forgot = app
        .post("/api/auth/forgot-password")
        .json(json!({ "email": "siti@example.com" }))
        .await;
    forgot.assert_status(200);

    let mailbox2 = app.get("/api/_taoh/dev-mail").await;
    let emails2: Value = mailbox2.json();
    let reset_text = emails2[0]["textBody"].as_str().expect("reset email captured");
    let reset_token = reset_text
        .split("Token: ")
        .nth(1)
        .expect("token line in reset email")
        .trim();

    let reset = app
        .post("/api/auth/reset-password")
        .json(json!({
            "email": "siti@example.com",
            "token": reset_token,
            "password": "newsecretpassword",
            "password_confirmation": "newsecretpassword"
        }))
        .await;
    reset.assert_status(200);

    // Login succeeds with the new password
    let login = app
        .post("/api/auth/login")
        .json(json!({
            "email": "siti@example.com",
            "password": "newsecretpassword"
        }))
        .await;
    login.assert_status(200);
    assert_eq!(login.json()["user"]["emailVerified"], true);

    Ok(())
}

#[taoh::test]
async fn dev_mail_is_blocked_in_production() -> taoh::Result<()> {
    let app = Application::configure()
        .with_envs([
            ("APP_DEBUG", "false"),
            ("APP_ENV", "production"),
            ("APP_KEY", "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="),
        ])
        .with_plugin(app::plugins::DevMailPlugin)
        .create();

    app.get("/api/_taoh/dev-mail").await.assert_status(404);
    Ok(())
}
