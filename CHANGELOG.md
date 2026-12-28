# Changelog — Catatan Kebaruan Taoh

Seluruh perubahan penting untuk rilis berikutnya dicatat di bawah bagian **Unreleased**.

## [Unreleased]

## [0.3.0] - 2026-12-28

### Added
- **Service Audit Trail Sistem Lengkap (`AuditLogPlugin`, `AuditEntry` & `audit_trail_middleware`)**:
  - Skema `audit_logs` diperluas (`actor_type`, `actor_email`, `event`, `subject_id`, `method`, `path`, `status_code`, `ip_address`, `user_agent`, `old_values`, `new_values`, `duration_ms`).
  - Middleware otomatis `audit_trail_middleware` merekam seluruh mutasi HTTP (`POST`, `PUT`, `PATCH`, `DELETE`) beserta aktor, IP, user-agent, status, dan durasi.
  - Builder `AuditEntry` dengan diff perubahan field otomatis (`diff()`) dan **redaksi otomatis kunci sensitif** (`password`, `token`, `secret`, `cookie`, dll.), pembersihan retensi terjadwal (`AUDIT_LOG_RETENTION_DAYS`), serta API JSON terfilter `GET /api/plugins/audit-log?action=&event=&subject=&actor_id=&limit=` (tanpa UI bawaan agar fleksibel untuk UI aplikasi pengguna).
- **Real-Time Push via SSE (`RealtimePlugin`, `/api/realtime/stream` & `useRealtimeEvent`)**:
  - `RealtimePlugin` & `RealtimeHub` (berbasis `taoh::http::sse::EventStream` + `tokio::sync::broadcast`) mendorong event real-time terisolasi per pengguna (`broadcast_to_user`) maupun global (`broadcast_all`) melalui `GET /api/realtime/stream` dengan *keep-alive* otomatis.
  - Hook React `useRealtimeEvent(eventName, handler)` berbagi satu koneksi `EventSource` per tab; `<NotificationBell />` kini menerima notifikasi `notification.created` secara instan tanpa menunggu polling.
- **CLI Export & Import Service Generator (`taoh make:export` & `taoh make:import`)**:
  - `taoh make:export <Nama> --model <Model>`: men-generate service ekspor CSV RFC 4180 (dengan UTF-8 BOM untuk Excel) di `src/exports/` yang otomatis membaca field publik model (melewati field sensitif seperti `password`/`token_hash`) dan menyediakan `to_csv()` + `to_response("file.csv")`.
  - `taoh make:import <Nama> --model <Model>`: men-generate service impor CSV di `src/imports/` lengkap dengan parser RFC 4180, validasi header & baris demi baris (`ImportReport` dengan nomor baris error spesifik), serta helper `import_bytes()` / `import_csv()`.
- **JWT Authentication Scaffolding (`taoh make:auth`) & Built-in HS256 JWT (`taoh::crypt::jwt`)**:
  - Modul `taoh::crypt::jwt` (`encode_hs256`, `decode_hs256`, `JwtClaims`, `JwtError`) dengan verifikasi HMAC-SHA256 *constant-time* dan validasi `exp` / `alg` tanpa dependensi eksternal tambahan.
  - Perintah CLI `taoh make:auth` (`--jwt`, `--force`) menghasilkan scaffolding autentikasi JWT lengkap: `src/services/jwt.rs` (access + refresh token), middleware `src/http/middleware/jwt_auth.rs`, handler `src/http/handlers/jwt_auth.rs` (`/api/jwt/{register,login,refresh,me,logout}`), serta klien TypeScript `resources/js/services/jwtAuth.ts` dengan auto-refresh token.
- **Alur Auth Produksi Lengkap, In-App Notifications & Dev Mail Viewer (`/dev/mail`)**:
  - **Forgot & Reset Password** (`/api/auth/forgot-password`, `/api/auth/reset-password`, halaman `/forgot-password` & `/reset-password`) dengan token SHA-256 berbatas waktu (60 menit) dan proteksi anti-enumerasi akun.
  - **Verifikasi Email** (`/api/auth/email/verification-notification`, `/api/auth/email/verify`, halaman `/verify-email` + banner di Dashboard).
  - **In-App Notification Center** (`/api/notifications`, `POST /api/notifications/{id}/read`, `POST /api/notifications/read-all`, komponen `<NotificationBell />` di Dashboard).
  - **Dev Mail Catcher & Viewer** (`DevMailPlugin`, `/api/_taoh/dev-mail`, halaman `/dev/mail`) khusus mode dev untuk pratinjau email HTML/Text tanpa SMTP (otomatis `404` di produksi).
- **Dev Debugbar & SQL Query Profiler (`DebugbarPlugin` & `<DevDebugbar />`)**:
  - Plugin `DebugbarPlugin` + middleware `debugbar_profiler` (`/api/_taoh/debugbar`) khusus mode development (`APP_DEBUG=true && !production`) yang merekam daftar query SQL per request, durasi eksekusi, penanda slow query (`>= 50ms`), dan **deteksi N+1 query otomatis** (`>= 3x` fingerprint SQL identik).
  - Panel mengambang `<DevDebugbar />` di sudut kiri bawah browser menampilkan tab **SQL Queries**, **Requests**, dan **Auth & App**; nonaktif total (`404`) di produksi.
- **Development Bug Inspector (Backend Rust, SQL Diagnostics & Frontend React)**:
  - **SQL & Database Error Diagnostics** (`taoh-core` + `taoh-database` + `taoh-http`): panel khusus kesalahan SQL pada HTML Debug Page dan payload JSON `5xx` mode development (`APP_DEBUG=true`) berisi query SQL, driver, koneksi, SQLSTATE/kode error, constraint, bindings terproteksi, durasi, serta **Saran Perbaikan** otomatis (tabel/kolom belum dimigrasi, syntax error, unique/FK/NOT NULL violation, permission denied, dll.).
  - **Code Frame & Stack Trace Multi-Frame**: menyorot baris kode Rust bermasalah (`source.lines`) dan daftar stack frame (`APP` vs `VENDOR`) lengkap dengan tombol **Salin Laporan Bug (Markdown)**; otomatis disembunyikan total saat `APP_DEBUG=false`.
  - **Frontend `DevErrorBoundary` & `DevErrorOverlay`**: menangkap crash render React (tanpa white screen), runtime JS error, unhandled promise rejection, serta error API `5xx`/SQL dari backend secara otomatis di mode dev, menampilkan potongan baris kode sumber TypeScript/JSX maupun Rust yang bermasalah.
- **Seeder Generator (`taoh make:seeder`), Default `UserSeeder`, TanStack Table & React Toastify**:
  - Perintah CLI `taoh make:seeder <Nama>` (dan flag `-s`/`--seeder` pada `taoh make:model`) untuk membuat file seeder data uji di `database/seeders/`.
  - `UserSeeder` bawaan (`database/seeders/user_seeder.rs`) yang idempoten untuk mengisi akun uji (`admin@example.com`, `manager@example.com`, `test@example.com`, plus 5 user sample).
  - **`@tanstack/react-table`** sebagai paket default komponen `<DataTable />` (sorting, global search, pagination) di starter kit & `taoh make:crud`.
  - **`react-toastify`** sebagai paket default notifikasi toast (`<ToastContainer />` + `toast.success/info/error`) di starter kit.
- **Preset `taoh new --minimal`, i18n (`ID`/`EN`), Playwright E2E & Cloud-Agnostic Core (`TAOH_CLOUD`)**:
  - Flag `--minimal` pada `taoh new` untuk proyek SPA ringan tanpa halaman Auth/RBAC/Monitor.
  - Dukungan multi-bahasa ringan (`resources/js/i18n/`, `useTranslation`, `<LanguageSwitcher />` `ID | EN`).
  - Suite uji E2E browser Playwright (`starter/e2e/app.spec.ts`, `playwright.config.ts`, `npm run test:e2e`).
  - Dukungan variabel environment cloud-agnostic `TAOH_CLOUD` & channel `taoh-cloud-socket` di `taoh-core`.
- **Ekosistem Plugin Lebih Kaya (`Plugin::migrations`, `Plugin::schedule`) & Plugin Referensi Resmi**: trait `taoh::plugin::Plugin` kini mendukung hook `migrations()` dan `schedule()`, dilengkapi `AuditLogPlugin` (`/api/plugins/audit-log`) dan `SettingsPlugin` (`/api/plugins/settings`).
- **File Upload Tervalidasi, Real-time Telemetry & System/Queue Monitor**: endpoint `/api/uploads` (`UploadedFile` + isolasi per-user + sanitasi nama file), `/api/realtime/snapshot` (`useRealtimeSnapshot`), `/api/admin/monitor` + halaman `/admin/monitor` beserta komponen `FileUpload`.
- **Full-Stack CRUD Generator (`taoh make:crud <Nama>`)**: membuat Model, Migration, Factory, Policy, CRUD Handler, Redux Slice, dan halaman React sekaligus dalam satu perintah.
- **Auth Lanjutan & Personal Access Tokens**: endpoint & halaman `/settings/profile` (edit profil, ganti password, buat/cabut Personal Access Token dengan SHA-256 via `taoh::hash::sha256_hex`).
- **UI Kit Reusable & Manajemen User–Role RBAC**: `DataTable`, `Modal`, `FormField`, `ToastContainer` (`toastSlice`), endpoint `GET /api/rbac/users` & `DELETE /api/rbac/roles/{id}`, serta penugasan role per pengguna di `/admin/rbac`.
- **End-to-End TypeScript Codegen (`taoh types:generate`)**: men-generate otomatis interface TypeScript (`resources/js/types/generated.ts`) dari struct Rust `#[taoh::input]`, `#[model]`, dan `Serialize` lengkap dengan dukungan `camelCase`, `Option<T>`, `Vec<T>`, dan `#[serde(skip)]`.
- **OpenAPI 3.1 & API Explorer (`/api/openapi.json`, `/api/docs`)**: endpoint spesifikasi OpenAPI 3.1.0 otomatis dan halaman explorer ringan (nonaktif di `production` kecuali `OPENAPI_ENABLED=true`).
- **Hardening Keamanan & Supply Chain**: verifikasi `SHA256SUMS.txt` di `install.sh` / `install.ps1`, middleware `security_headers` + CSP nonce, allowlist `CORS_ALLOWED_ORIGINS`, proteksi channel privat `users.{id}`, serta pin commit SHA di GitHub Actions.
- **Developer Experience CLI**: `taoh upgrade`, `taoh doctor`, serta generator `make:model`, `make:migration`, `make:handler`, `make:middleware`, `make:job`, `make:command`.
- **Starter Kit Full-Stack Auth + RBAC UI**: endpoint `/api/auth/*`, SPA Router (`resources/js/router/`), form validation helper `useFormErrors`, halaman Login, Register, Dashboard, dan RBAC Admin.
- **CI, Docker & Situs Dokumentasi (`https://taoh.github.io`)**: `.github/workflows/ci.yml`, `Dockerfile` + `docker-compose.yml`, serta generator situs dokumentasi statis `docs-site/`.

## [0.2.11] - 2026-12-23
- Animasi hero kanan **TAOH** merah-putih kumpulan kode program (`TaohArtwork`).

## [0.2.10] - 2026-12-23
- Favicon multi-size emblem **T** belang merah-putih khas Madura (`starter/public/favicon.ico`).

## [0.2.9] - 2026-12-23
- Logo CLI ASCII **TAOH** pada `taoh dev` & `taoh version`, serta logo landing page belang merah-putih khas Madura.
