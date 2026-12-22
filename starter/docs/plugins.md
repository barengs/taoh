# Plugin Development

- [Introduction](#introduction)
- [Plugin lifecycle](#plugin-lifecycle)
- [Generating a plugin with the CLI](#generating-a-plugin-with-the-cli)
    - [In-app plugin](#in-app-plugin)
    - [Standalone distributable crate](#standalone-distributable-crate)
- [Building a backend plugin](#building-a-backend-plugin)
    - [Registering plugins in your application](#registering-plugins-in-your-application)
    - [Inspecting active plugins](#inspecting-active-plugins)
- [Frontend plugins](#frontend-plugins)
- [Testing plugins](#testing-plugins)
- [Next steps](#next-steps)

<a name="introduction"></a>
## Introduction

Taoh menyediakan **arsitektur plugin first-class** (`taoh::plugin`) agar fitur modular — seperti audit log, SSO, manajemen pengumuman, integrasi pembayaran, atau modul domain khusus — dapat dikemas dalam satu unit rapi dan dipasang hanya dengan satu baris di `src/app.rs`.

<a name="plugin-lifecycle"></a>
## Plugin lifecycle

Setiap plugin mengimplementasikan trait `taoh::plugin::Plugin`:

```rust
pub trait Plugin: Send + Sync + 'static {
    fn meta(&self) -> PluginMeta;
    fn config(&self, config: &mut Config, env: &Env) {}
    fn register(&self, app: &mut Registrar) {}
    fn boot(&self, app: &Container) -> impl Future<Output = taoh::Result<()>> + Send {
        async { Ok(()) }
    }
}
```

1. **`meta()`** — Identitas plugin (`id`, `name`, `version`, `description`) yang otomatis masuk ke `PluginRegistry`, tampil di `taoh plugins:list`, dan dikirim ke frontend via `GET /api/bootstrap`.
2. **`config(&mut Config, &Env)`** — Menetapkan nilai konfigurasi default dari `.env` (dapat dioverride oleh file di `src/config/`).
3. **`register(&mut Registrar)`** — Mendaftarkan service container, route web/API, middleware, command CLI, jadwal task, migrasi, seeder, event listener, view namespace, atau custom driver.
4. **`boot(&Container)`** — Menjalankan validasi atau inisialisasi setelah seluruh plugin dan aplikasi selesai terdaftar.

<a name="generating-a-plugin-with-the-cli"></a>
## Generating a plugin with the CLI

<a name="in-app-plugin"></a>
### In-app plugin

```shell
taoh make:plugin announcements
```

Menghasilkan `src/plugins/announcements.rs` dan mendaftarkannya otomatis di `src/plugins/mod.rs`.

<a name="standalone-distributable-crate"></a>
### Standalone distributable crate

```shell
taoh make:plugin audit-log --crate
```

Menghasilkan crate Rust mandiri `taoh-plugin-audit-log/` (`Cargo.toml` + `src/lib.rs`) yang siap digunakan lintas proyek atau dipublikasikan ke registry Cargo.

<a name="building-a-backend-plugin"></a>
## Building a backend plugin

```rust
use serde_json::json;
use taoh::config::{Config, Env};
use taoh::container::{Container, Inject, Registrar};
use taoh::plugin::{Plugin, PluginMeta};
use taoh::prelude::*;

#[derive(Debug, Clone)]
pub struct AuditConfig {
    pub enabled: bool,
    pub retention_days: u32,
}

#[derive(Debug, Clone)]
pub struct AuditService {
    pub retention_days: u32,
}

pub struct AuditLogPlugin;

impl Plugin for AuditLogPlugin {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "audit-log",
            name: "Audit Log",
            version: "0.1.0",
            description: "Mencatat aktivitas penting dan menyediakan endpoint status audit.",
        }
    }

    fn config(&self, config: &mut Config, env: &Env) {
        config.set(AuditConfig {
            enabled: env.get("AUDIT_ENABLED").unwrap_or(true),
            retention_days: env.get("AUDIT_RETENTION_DAYS").unwrap_or(90),
        });
    }

    fn register(&self, app: &mut Registrar) {
        let cfg = app.config().section::<AuditConfig>().clone();
        app.instance(AuditService {
            retention_days: cfg.retention_days,
        });

        if cfg.enabled {
            app.routing().api(|route| {
                route.get("/plugins/audit-log/status", status);
            });
        }
    }

    async fn boot(&self, app: &Container) -> taoh::Result<()> {
        let audit = app.resolve::<AuditService>().await?;
        if audit.retention_days == 0 {
            return Err(taoh::Error::msg("AUDIT_RETENTION_DAYS harus lebih besar dari 0"));
        }
        Ok(())
    }
}

async fn status(audit: Inject<AuditService>) -> Json<serde_json::Value> {
    Json(json!({ "retentionDays": audit.retention_days }))
}
```

<a name="registering-plugins-in-your-application"></a>
### Registering plugins in your application

Daftarkan satu atau banyak plugin di `src/app.rs`:

```rust
Application::configure()
    .with_plugins(|plugins| {
        plugins
            .add(crate::plugins::SystemInfoPlugin)
            .add(crate::plugins::AuditLogPlugin);
    })
```

<a name="inspecting-active-plugins"></a>
### Inspecting active plugins

```shell
taoh plugins:list
taoh plugins:list --json
```

Di dalam handler atau service Rust:

```rust
use taoh::container::Inject;
use taoh::plugin::PluginRegistry;

pub async fn active_count(registry: Inject<PluginRegistry>) -> String {
    format!("Aktif: {}", registry.len())
}
```

<a name="frontend-plugins"></a>
## Frontend plugins

Plugin dapat mendaftarkan halaman SPA dan tautan navigasi melalui `resources/js/plugins/`:

```tsx
// resources/js/plugins/announcements.tsx
import { registerPlugin } from '@/plugins';

function AnnouncementsPage({ onNavigate }: { onNavigate: (path: string) => void }) {
    return (
        <main className="mx-auto max-w-3xl p-8">
            <h1 className="text-xl font-semibold">Pengumuman</h1>
            <button type="button" onClick={() => onNavigate('/')} className="mt-4 rounded border px-4 py-1.5 text-sm">
                Kembali
            </button>
        </main>
    );
}

registerPlugin({
    id: 'announcements',
    name: 'Announcements',
    version: '0.1.0',
    navItems: [{ label: 'Pengumuman', path: '/announcements' }],
    routes: [{ path: '/announcements', title: 'Pengumuman', component: AnnouncementsPage }],
});
```

Import file plugin tersebut di `resources/js/app.tsx`, dan `AppShell.tsx` akan otomatis mencocokkan route serta memperbarui judul dokumen.

<a name="testing-plugins"></a>
## Testing plugins

```rust
use taoh::plugin::PluginRegistry;
use taoh::testing::prelude::*;

#[taoh::test]
async fn system_info_plugin_responds(app: Application) {
    let registry = app.resolve::<PluginRegistry>().await;
    assert!(registry.has("system-info"));

    app.get("/api/plugins/system-info")
        .await
        .assert_ok()
        .assert_json_path("pluginCount", 1);
}
```

<a name="next-steps"></a>
## Next steps

- [Testing](testing.md)
- [Deployment](deployment.md)
