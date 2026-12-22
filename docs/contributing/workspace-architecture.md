# Arsitektur Workspace Framework Taoh

- [Peta 25 Crate](#peta-25-crate)
- [Pola Library Name `taoh`](#pola-library-name-taoh)
- [Mekanisme Embedded Starter di `taoh-cli`](#mekanisme-embedded-starter)
- [Pemisahan Dokumentasi Pengguna vs Kontributor](#pemisahan-dokumentasi)

<a name="peta-25-crate"></a>
## Peta 25 Crate

```text
taoh/
├── Cargo.toml                      # Root Cargo workspace (resolver = "3")
├── CONTRIBUTING.md                 # Panduan kontribusi utama
├── docs/contributing/              # Dokumentasi internal kontributor (tidak ikut `taoh new`)
├── scripts/                        # Installer lintas OS (`install.sh`, `install.ps1`)
├── .github/workflows/release.yml   # CI/CD build binary rilis Windows, macOS, Linux
├── crates/
│   ├── taoh/                       # Crate facade publik (`taoh::*`, `taoh::plugin`, `taoh::rbac`)
│   ├── taoh-cli/                   # Binary CLI mandiri (`build.rs` meng-embed `starter/`)
│   ├── taoh-core/                  # Config, DI container, context, errors, time, crypt
│   ├── taoh-http/                  # Routing, middleware, validation, session, views, auth
│   ├── taoh-database/              # Schema builder, migrations, query builder, ORM models
│   ├── taoh-console/               # Console commands, terminal output, tables
│   ├── taoh-cache/                 # Cache drivers & rate limiting
│   ├── taoh-queue/                 # Background jobs, batches, chains & workers
│   ├── taoh-workflow/              # Durable workflows
│   ├── taoh-events/                # Event dispatcher & broadcasting
│   ├── taoh-notifications/         # Mail, SMS, Slack & notifications
│   ├── taoh-schedule/              # Task scheduler & process runner
│   ├── taoh-redis/                 # Named Redis connections & pub/sub
│   ├── taoh-client/                # Typed async HTTP client
│   ├── taoh-feature/               # Feature flags
│   ├── taoh-search/                # Full-text search
│   ├── taoh-vite/                  # Integrasi manifest & HMR Vite Plus
│   └── taoh-*-macros/              # 7 crate procedural macros (`#[taoh::*]`)
└── starter/                        # Starter kit aplikasi + Dokumentasi Pengguna (`starter/docs/`)
```

<a name="pola-library-name-taoh"></a>
## Pola Library Name `taoh`

Seluruh sub-crate runtime (`taoh-core`, `taoh-http`, `taoh-database`, dll.) menetapkan `[lib] name = "taoh"` dan `extern crate self as taoh;` sehingga nama tipe di pesan error compiler serta ekspansi proc-macro selalu konsisten dibaca sebagai `taoh::...`.

Sub-crate internal menggunakan `doctest = false` agar doctest publik cukup dijalankan pada crate facade `crates/taoh`.

<a name="mekanisme-embedded-starter"></a>
## Mekanisme Embedded Starter di `taoh-cli`

Agar pengguna di Windows, macOS, dan Linux cukup mengunduh **1 binary `taoh`** tanpa men-clone repositori ini:

1. `crates/taoh-cli/build.rs` memindai seluruh isi `../../starter/` saat kompilasi (mengabaikan `node_modules`, `target`, `.git`, `public/build`, `public/hot`, `.env`, dan `package-lock.json`).
2. `build.rs` menghasilkan `$OUT_DIR/embedded_starter.rs` berisi konstanta `EMBEDDED_STARTER: &[(&str, &[u8])]` menggunakan `include_bytes!`.
3. Saat pengguna menjalankan `taoh new my-app` atau `taoh make:rbac`, `crates/taoh-cli/src/scaffold.rs` mengekstrak file langsung dari `EMBEDDED_STARTER` dan secara default menuliskan dependensi Git (`https://github.com/barengs/taoh.git`) ke `Cargo.toml` proyek baru.

<a name="pemisahan-dokumentasi"></a>
## Pemisahan Dokumentasi Pengguna vs Kontributor

- **Semua perubahan API publik** (`taoh::*`, CLI, RBAC, plugin, frontend starter) wajib diperbarui di [`starter/docs/`](../../starter/docs/documentation.md).
- **Semua perubahan arsitektur internal, workspace, CI/CD, atau rilis** didokumentasikan di `docs/contributing/`.
