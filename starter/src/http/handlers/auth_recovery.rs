use std::time::Duration;

use serde_json::json;
use taoh::auth::Authenticated;
use taoh::db::{self, col, values};
use taoh::hash::Password;
use taoh::http::StatusCode;
use taoh::model::update;
use taoh::prelude::*;

use crate::http::handlers::notifications;
use crate::models::User;
use crate::plugins::dev_mail::send_or_capture_mail;

#[taoh::input]
#[validate(anyone)]
pub struct ForgotPasswordInput {
    #[validate(required, email)]
    pub email: String,
}

#[taoh::input]
#[validate(anyone)]
pub struct ResetPasswordInput {
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub token: String,
    #[validate(required, min_length(8), confirmed)]
    pub password: Password,
}

#[taoh::input]
#[validate(anyone)]
pub struct VerifyEmailInput {
    #[validate(required)]
    pub token: String,
}

#[derive(Debug, db::FromRow)]
struct ResetTokenRow {
    token_hash: String,
    expires_at: taoh::time::Timestamp,
}

#[derive(Debug, db::FromRow)]
struct VerificationTokenRow {
    id: i64,
    user_id: i64,
    expires_at: taoh::time::Timestamp,
}

fn app_base_url() -> String {
    taoh::config().app.url.trim_end_matches('/').to_owned()
}

pub async fn forgot_password(Valid(input): Valid<ForgotPasswordInput>) -> taoh::Result<Response> {
    let email = input.email.trim().to_ascii_lowercase();

    if let Some(_user) = User::query().filter(User::email.eq(email.as_str())).first().await? {
        let plain_token = taoh::str::random(48);
        let token_hash = taoh::hash::sha256_hex(&plain_token);
        let now: taoh::time::Timestamp = taoh::now().into();
        let expires_at = now + Duration::from_secs(60 * 60);

        let _ = db::table("password_reset_tokens")
            .filter(col("email").eq(email.as_str()))
            .delete()
            .await;

        db::table("password_reset_tokens")
            .insert(values! {
                email: email.as_str(),
                token_hash: token_hash.as_str(),
                expires_at: &expires_at,
                created_at: &now,
            })
            .await?;

        let reset_url = format!("{}/reset-password?email={}&token={plain_token}", app_base_url(), email);
        let text_body = format!(
            "Permintaan reset password diterima.\n\nBuka tautan berikut (berlaku 60 menit):\n{reset_url}\n\nToken: {plain_token}"
        );
        let html_body = format!(
            r#"<div style="font-family:sans-serif;max-width:520px"><h2>Reset Password</h2><p>Klik tombol di bawah untuk mengatur ulang kata sandi Anda (berlaku 60 menit):</p><p><a href="{reset_url}" style="display:inline-block;padding:10px 18px;background:#DC2626;color:#fff;text-decoration:none;border-radius:6px">Atur Ulang Password</a></p><p style="font-size:12px;color:#666">Atau salin tautan: {reset_url}</p></div>"#
        );

        send_or_capture_mail(&email, "Reset Password Akun Anda", text_body, html_body).await;
    }

    // Always return 200 to prevent account enumeration.
    Ok(Json(json!({
        "message": "Jika email terdaftar, tautan reset password telah dikirim."
    }))
    .into_response())
}

pub async fn reset_password(Valid(input): Valid<ResetPasswordInput>) -> taoh::Result<Response> {
    let email = input.email.trim().to_ascii_lowercase();
    let expected_hash = taoh::hash::sha256_hex(input.token.trim());

    let row = db::table("password_reset_tokens")
        .select(["token_hash", "expires_at"])
        .filter(col("email").eq(email.as_str()))
        .first::<ResetTokenRow>()
        .await?;

    let Some(row) = row else {
        return Ok((
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({
                "message": "Token reset password tidak valid atau sudah kadaluwarsa.",
                "errors": { "token": ["Token reset password tidak valid atau sudah kadaluwarsa."] }
            })),
        )
            .into_response());
    };

    if row.token_hash != expected_hash || row.expires_at < taoh::now().into() {
        return Ok((
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({
                "message": "Token reset password tidak valid atau sudah kadaluwarsa.",
                "errors": { "token": ["Token reset password tidak valid atau sudah kadaluwarsa."] }
            })),
        )
            .into_response());
    }

    let Some(mut user) = User::query().filter(User::email.eq(email.as_str())).first().await? else {
        return Ok((
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({
                "message": "Pengguna tidak ditemukan.",
                "errors": { "email": ["Pengguna tidak ditemukan."] }
            })),
        )
            .into_response());
    };

    let user_id = user.id;
    update!(user {
        password: input.password,
    })
    .await?;

    let _ = db::table("password_reset_tokens")
        .filter(col("email").eq(email.as_str()))
        .delete()
        .await;

    let _ = notifications::notify(
        user_id,
        "Password Diperbarui",
        "Kata sandi akun Anda berhasil direset.",
        Some("/settings/profile"),
    )
    .await;

    Ok(Json(json!({ "message": "Password berhasil diperbarui. Silakan masuk kembali." })).into_response())
}

pub async fn send_verification_email(Authenticated(user): Authenticated<User>) -> taoh::Result<Response> {
    if user.email_verified_at.is_some() {
        return Ok(Json(json!({ "message": "Email Anda sudah terverifikasi." })).into_response());
    }

    let plain_token = taoh::str::random(48);
    let token_hash = taoh::hash::sha256_hex(&plain_token);
    let now: taoh::time::Timestamp = taoh::now().into();
    let expires_at = now + Duration::from_secs(24 * 60 * 60);

    let _ = db::table("email_verification_tokens")
        .filter(col("user_id").eq(user.id as i64))
        .delete()
        .await;

    db::table("email_verification_tokens")
        .insert(values! {
            user_id: user.id as i64,
            token_hash: token_hash.as_str(),
            expires_at: &expires_at,
            created_at: &now,
        })
        .await?;

    let verify_url = format!("{}/verify-email?token={plain_token}", app_base_url());
    let text_body = format!(
        "Halo {},\n\nVerifikasi email Anda dengan membuka tautan berikut (berlaku 24 jam):\n{verify_url}",
        user.name
    );
    let html_body = format!(
        r#"<div style="font-family:sans-serif;max-width:520px"><h2>Verifikasi Email</h2><p>Halo <strong>{}</strong>, klik tombol berikut untuk memverifikasi alamat email Anda:</p><p><a href="{verify_url}" style="display:inline-block;padding:10px 18px;background:#DC2626;color:#fff;text-decoration:none;border-radius:6px">Verifikasi Email</a></p><p style="font-size:12px;color:#666">Tautan: {verify_url}</p></div>"#,
        user.name
    );

    send_or_capture_mail(&user.email, "Verifikasi Alamat Email Anda", text_body, html_body).await;

    Ok(Json(json!({ "message": "Tautan verifikasi email telah dikirim." })).into_response())
}

pub async fn verify_email(Valid(input): Valid<VerifyEmailInput>) -> taoh::Result<Response> {
    let expected_hash = taoh::hash::sha256_hex(input.token.trim());

    let row = db::table("email_verification_tokens")
        .select(["id", "user_id", "expires_at"])
        .filter(col("token_hash").eq(expected_hash.as_str()))
        .first::<VerificationTokenRow>()
        .await?;

    let Some(row) = row else {
        return Ok((
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({
                "message": "Token verifikasi email tidak valid atau sudah digunakan.",
                "errors": { "token": ["Token verifikasi tidak valid atau sudah digunakan."] }
            })),
        )
            .into_response());
    };

    if row.expires_at < taoh::now().into() {
        return Ok((
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({
                "message": "Token verifikasi email telah kadaluwarsa.",
                "errors": { "token": ["Token verifikasi telah kadaluwarsa."] }
            })),
        )
            .into_response());
    }

    let user_id = row.user_id as u64;
    if let Some(mut user) = User::find(user_id).await? {
        update!(user {
            email_verified_at: Some(taoh::now()),
        })
        .await?;
    }

    let _ = db::table("email_verification_tokens")
        .filter(col("id").eq(row.id))
        .delete()
        .await;

    let _ = notifications::notify(
        user_id,
        "Email Terverifikasi",
        "Alamat email akun Anda telah berhasil diverifikasi.",
        Some("/dashboard"),
    )
    .await;

    Ok(Json(json!({ "message": "Email berhasil diverifikasi." })).into_response())
}
