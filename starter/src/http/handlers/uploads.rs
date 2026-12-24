use serde::Serialize;
use taoh::auth::Authenticated;
use taoh::http::{Created, UploadedFile};
use taoh::prelude::*;
use taoh::routing::Params;

use crate::models::User;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadedFileRecord {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub content_type: Option<String>,
}

#[taoh::input]
#[validate(authenticated)]
pub struct UploadForm {
    #[validate(required, max_kilobytes(5120))]
    pub file: UploadedFile,
}

fn user_upload_dir(user_id: u64) -> std::path::PathBuf {
    taoh::config()
        .app
        .base_path
        .join("storage/app/uploads")
        .join(user_id.to_string())
}

fn sanitize_filename(raw: &str) -> Option<String> {
    let base = std::path::Path::new(raw).file_name()?.to_str()?;
    let cleaned: String = base
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_') {
                ch
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." || cleaned.starts_with('.') {
        return None;
    }
    Some(cleaned)
}

pub async fn index(Authenticated(user): Authenticated<User>) -> taoh::Result<Json<Vec<UploadedFileRecord>>> {
    let dir = user_upload_dir(user.id);
    if !dir.exists() {
        return Ok(Json(Vec::new()));
    }

    let mut entries = tokio::fs::read_dir(&dir).await?;
    let mut files = Vec::new();
    while let Some(entry) = entries.next_entry().await? {
        let meta = entry.metadata().await?;
        if !meta.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        files.push(UploadedFileRecord {
            path: format!("uploads/{}/{name}", user.id),
            name,
            size: meta.len(),
            content_type: None,
        });
    }
    files.sort_by(|a, b| a.name.cmp(&b.name));

    Ok(Json(files))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UploadForm>,
) -> taoh::Result<Created<UploadedFileRecord>> {
    let dir = user_upload_dir(user.id);
    tokio::fs::create_dir_all(&dir).await?;

    let safe_name = sanitize_filename(form.file.client_name())
        .unwrap_or_else(|| format!("upload-{}", taoh::str::random(8)));
    let stored_name = format!("{}-{safe_name}", taoh::str::random(6));
    let bytes = form.file.bytes().await?;
    let dest = dir.join(&stored_name);
    tokio::fs::write(&dest, &bytes).await?;

    Ok(Created(UploadedFileRecord {
        path: format!("uploads/{}/{stored_name}", user.id),
        name: stored_name,
        size: form.file.size(),
        content_type: form.file.content_type().map(ToOwned::to_owned),
    }))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(name): Params<String>,
) -> taoh::Result<Response> {
    let Some(safe_name) = sanitize_filename(&name) else {
        return Ok(StatusCode::BAD_REQUEST.into_response());
    };
    if safe_name != name {
        return Ok(StatusCode::BAD_REQUEST.into_response());
    }

    let target = user_upload_dir(user.id).join(&safe_name);
    if !target.exists() {
        return Ok(StatusCode::NOT_FOUND.into_response());
    }

    tokio::fs::remove_file(&target).await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}
