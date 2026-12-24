use serde::Serialize;
use taoh::auth::Authenticate;
use taoh::container::Registrar;
use taoh::db::{self, col, values};
use taoh::plugin::{Plugin, PluginMeta};
use taoh::prelude::*;

use crate::http::middleware::require_permission;

#[derive(Debug, Clone, Serialize, db::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SettingRecord {
    pub key: String,
    pub value: String,
}

#[taoh::input]
#[validate(authenticated)]
pub struct SaveSettingInput {
    #[validate(required, max_length(120))]
    pub key: String,
    #[validate(max_length(2000))]
    pub value: String,
}

/// Official reference plugin for database-backed dynamic application settings.
pub struct SettingsPlugin;

impl SettingsPlugin {
    pub async fn get(key: &str) -> taoh::Result<Option<String>> {
        let row: Option<SettingRecord> = db::table("app_settings")
            .select(["key", "value"])
            .filter(col("key").eq(key))
            .first()
            .await?;
        Ok(row.map(|r| r.value))
    }

    pub async fn set(key: &str, value: &str) -> taoh::Result<SettingRecord> {
        let now = taoh::now();
        let existing = Self::get(key).await?;
        if existing.is_some() {
            db::table("app_settings")
                .filter(col("key").eq(key))
                .update(values! {
                    value: value,
                    updated_at: &now,
                })
                .await?;
        } else {
            db::table("app_settings")
                .insert(values! {
                    key: key,
                    value: value,
                    created_at: &now,
                    updated_at: &now,
                })
                .await?;
        }

        Ok(SettingRecord {
            key: key.to_owned(),
            value: value.to_owned(),
        })
    }
}

impl Plugin for SettingsPlugin {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "settings",
            name: "Dynamic Settings",
            version: "0.1.0",
            description: "Stores dynamic key-value settings in app_settings under /api/plugins/settings.",
        }
    }

    fn register(&self, app: &mut Registrar) {
        app.routing().web(|route| {
            route
                .prefix("/api/plugins/settings")
                .middleware(Authenticate)
                .group(|route| {
                    route.get("/", index).middleware(require_permission("roles.view"));
                    route.put("/", upsert).middleware(require_permission("roles.manage"));
                });
        });
    }
}

async fn index() -> taoh::Result<Json<Vec<SettingRecord>>> {
    let rows = db::table("app_settings")
        .select(["key", "value"])
        .order_by("key")
        .get::<SettingRecord>()
        .await?;

    Ok(Json(rows))
}

async fn upsert(Valid(input): Valid<SaveSettingInput>) -> taoh::Result<Json<SettingRecord>> {
    let saved = SettingsPlugin::set(&input.key, &input.value).await?;
    Ok(Json(saved))
}
