use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use serde::Serialize;
use taoh::container::{Inject, Registrar};
use taoh::http::StatusCode;
use taoh::plugin::{Plugin, PluginMeta};
use taoh::prelude::*;

const MAX_DEV_EMAILS: usize = 50;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CapturedEmail {
    pub id: u64,
    pub to: String,
    pub subject: String,
    pub text_body: String,
    pub html_body: String,
    pub sent_at: String,
}

#[derive(Debug, Clone, Default)]
pub struct DevMailbox {
    inner: Arc<Mutex<VecDeque<CapturedEmail>>>,
    next_id: Arc<AtomicU64>,
}

impl DevMailbox {
    pub fn push(&self, to: impl Into<String>, subject: impl Into<String>, text_body: String, html_body: String) {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        let email = CapturedEmail {
            id,
            to: to.into(),
            subject: subject.into(),
            text_body,
            html_body,
            sent_at: taoh::now().to_string(),
        };
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        guard.push_front(email);
        while guard.len() > MAX_DEV_EMAILS {
            guard.pop_back();
        }
    }

    #[must_use]
    pub fn all(&self) -> Vec<CapturedEmail> {
        let guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        guard.iter().cloned().collect()
    }

    pub fn clear(&self) {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        guard.clear();
    }
}

fn is_dev_mail_enabled() -> bool {
    let cfg = taoh::config();
    cfg.app.debug && !cfg.app.env.is_production()
}

/// Logs an outgoing application email and captures it in [`DevMailbox`] during
/// local development so developers can inspect and click verification/reset links
/// at `/dev/mail` without setting up an SMTP server.
pub async fn send_or_capture_mail(to: &str, subject: &str, text_body: String, html_body: String) {
    tracing::info!(to = %to, subject = %subject, "outgoing application email");

    if is_dev_mail_enabled()
        && let Ok(mailbox) = taoh::resolve::<DevMailbox>().await
    {
        mailbox.push(to, subject, text_body, html_body);
    }
}

async fn index(mailbox: Inject<DevMailbox>) -> Response {
    if !is_dev_mail_enabled() {
        return StatusCode::NOT_FOUND.into_response();
    }
    Json(mailbox.all()).into_response()
}

async fn clear(mailbox: Inject<DevMailbox>) -> Response {
    if !is_dev_mail_enabled() {
        return StatusCode::NOT_FOUND.into_response();
    }
    mailbox.clear();
    StatusCode::NO_CONTENT.into_response()
}

/// Development-only in-memory mailbox plugin exposing `/api/_taoh/dev-mail`.
///
/// Automatically returns `404` when `APP_DEBUG=false` or `APP_ENV=production`.
pub struct DevMailPlugin;

impl Plugin for DevMailPlugin {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "dev-mail",
            name: "Dev Mail Catcher",
            version: "0.1.0",
            description: "Captures outgoing auth & app emails in memory for preview at /dev/mail in development.",
        }
    }

    fn register(&self, app: &mut Registrar) {
        let _ = app.builder::<DevMailbox>();
        app.routing().web(|route| {
            route.prefix("/api/_taoh/dev-mail").group(|route| {
                route.get("/", index);
                route.delete("/", clear);
            });
        });
    }
}
