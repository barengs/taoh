# Changelog & Catatan Kebaruan

Daftar pembaruan yang disiapkan untuk rilis berikutnya dari **Taoh Framework**.

## Versi Berikutnya (Unreleased)

_Belum ada perubahan baru._

## v0.3.0 (2026-12-28)

### Service Audit Trail Sistem (Backend-Only)
- **`AuditLogPlugin` v0.2 & `AuditEntry`**: merekam aktivitas domain dengan diff nilai lama/baru (`old_values`/`new_values`) serta **redaksi otomatis** field sensitif (`password`, `token`, `secret`).
- **`audit_trail_middleware`**: otomatis mencatat semua request mutasi HTTP (`POST`/`PUT`/`PATCH`/`DELETE`) beserta aktor, IP, user-agent, kode status, dan durasi ke `audit_logs`.
- **API JSON Terfilter & Retensi Terjadwal**: `GET /api/plugins/audit-log?action=&event=&subject=&actor_id=&limit=` (dilindungi izin `roles.view`, tanpa UI paksa sehingga bebas dihubungkan ke UI aplikasi Anda) plus pembersihan otomatis harian via `AUDIT_LOG_RETENTION_DAYS`.

### Real-Time Push via SSE (`/api/realtime/stream` & `useRealtimeEvent`)
- **`RealtimePlugin` & `RealtimeHub`**: push event real-time berbasis Server-Sent Events (`GET /api/realtime/stream`) dengan isolasi saluran per pengguna (`broadcast_to_user`) dan broadcast global (`broadcast_all`).
- **React `useRealtimeEvent` & Live `<NotificationBell />`**: koneksi `EventSource` bersama per tab browser sehingga notifikasi baru (`notification.created`) muncul seketika beserta toast real-time.

### CLI Export & Import Service (`taoh make:export` & `taoh make:import`)
- **`taoh make:export <Nama> --model <Model>`**: menghasilkan service ekspor CSV siap unduh (`to_csv()`, `to_response()`) dengan UTF-8 BOM untuk Excel dan pemetaan kolom otomatis dari struct model (field sensitif otomatis dilewati).
- **`taoh make:import <Nama> --model <Model>`**: menghasilkan service impor CSV dengan parser RFC 4180, validasi header & baris demi baris (`ImportReport` berisi daftar error beserta nomor baris), serta `import_bytes()` untuk file upload.

### JWT Auth Scaffolding (`taoh make:auth`) & `taoh::crypt::jwt`
- **`taoh::crypt::jwt`**: modul HS256 JWT bawaan (`encode_hs256`, `decode_hs256`, `JwtClaims`, `JwtError`) dengan verifikasi *constant-time*.
- **`taoh make:auth`**: satu perintah CLI untuk men-generate `src/services/jwt.rs`, middleware `jwt_auth`, handler `/api/jwt/{register,login,refresh,me,logout}`, dan klien TypeScript `resources/js/services/jwtAuth.ts` dengan auto-refresh pada `401`.

### Auth Produksi Lengkap, In-App Notifications & Dev Mail Viewer
- **Lupa & Reset Password**: endpoint `/api/auth/forgot-password` & `/api/auth/reset-password` beserta halaman `/forgot-password` dan `/reset-password` memakai token ter-hash SHA-256 (berlaku 60 menit).
- **Verifikasi Email**: endpoint `/api/auth/email/verification-notification` & `/api/auth/email/verify`, halaman `/verify-email`, serta banner verifikasi di Dashboard.
- **In-App Notification Center**: tabel `notifications`, API `/api/notifications`, dan dropdown `<NotificationBell />` dengan badge jumlah belum dibaca.
- **Dev Mail Viewer (`/dev/mail`)**: plugin `DevMailPlugin` menangkap email keluar di mode development untuk pratinjau HTML/Text langsung di browser (otomatis `404` di produksi).

### Dev Debugbar & SQL Query Profiler (`APP_DEBUG=true`)
- **`DebugbarPlugin` & `debugbar_profiler`**: merekam setiap request beserta seluruh query SQL, durasi eksekusi, deteksi slow query (`>= 50ms`), serta **peringatan otomatis N+1 query** pada endpoint dev `/api/_taoh/debugbar` (otomatis `404` di produksi).
- **`<DevDebugbar />`**: toolbar mengambang khusus mode development dengan tab **SQL Queries**, **Requests**, dan **Auth & App**.

### Development Bug Inspector (Backend Rust, SQL & Frontend React)
- **Diagnostik Error SQL & Database**: saat `APP_DEBUG=true`, error query SQL menampilkan panel khusus berisi query SQL, driver, koneksi, kode SQLSTATE, constraint, durasi, bindings, dan **Saran Perbaikan** otomatis baik pada halaman debug HTML maupun payload JSON API `5xx`.
- **Baris Kode Sumber & Stack Trace Multi-Frame**: halaman debug Rust dan respons JSON dev menyertakan cuplikan baris kode sumber dengan penanda baris bermasalah, daftar frame (`APP` vs `VENDOR`), serta tombol **Salin Laporan Bug (Markdown)**. Semua detail sensitif tetap otomatis disembunyikan saat `APP_DEBUG=false`.
- **Frontend `DevErrorBoundary` & `DevErrorOverlay`**: menangkap crash komponen React, runtime error, unhandled rejection, dan respons API `5xx`/SQL dari backend dalam overlay interaktif di mode development beserta baris kode sumber TypeScript/JSX maupun Rust.

### Seeder Generator, `UserSeeder` Default, TanStack Table & React Toastify
- **`taoh make:seeder <Nama>`** (dan flag `-s`/`--seeder` pada `taoh make:model`): men-generate file seeder data uji otomatis di `database/seeders/`.
- **`UserSeeder` default (`database/seeders/user_seeder.rs`)**: mengisi data uji awal secara idempoten (`admin@example.com`, `manager@example.com`, `test@example.com`, dan 5 pengguna acak). Jalankan `taoh db:seed` atau `taoh db:seed user_seeder`.
- **`@tanstack/react-table`**: menjadi mesin default komponen `<DataTable />` dengan dukungan sorting, filter pencarian global, dan pagination.
- **`react-toastify`**: menjadi paket default toast notifikasi (`<ToastContainer />` dan helper `toast`).

### Preset Minimal, i18n (`ID`/`EN`) & Playwright E2E
- **`taoh new <nama> --minimal`**: preset starter ringan tanpa halaman Auth/RBAC/Monitor untuk aplikasi SPA/API ramping.
- **i18n Bawaan (`ID | EN`)**: `I18nProvider`, hook `useTranslation`, dan tombol `<LanguageSwitcher />` di halaman utama.
- **Playwright E2E (`npm run test:e2e`)**: skenario pengujian browser otomatis untuk alur Landing → Register → Dashboard → Profile → Logout & OpenAPI.
- **Konfigurasi Cloud-Agnostic**: dukungan `TAOH_CLOUD` dan channel log `taoh-cloud-socket`.

### Ekosistem Plugin Lebih Kaya & Plugin Resmi
- **Hook `Plugin::migrations` & `Plugin::schedule`**: plugin kini dapat mendaftarkan migrasi database dan task terjadwal secara langsung melalui trait `taoh::plugin::Plugin`.
- **`AuditLogPlugin` & `SettingsPlugin`**: dua plugin referensi siap pakai di `src/plugins/` untuk mencatat audit log (`/api/plugins/audit-log`) dan menyimpan pengaturan dinamis (`/api/plugins/settings`).

### File Upload, Real-time & System Monitor
- **Upload File Tervalidasi (`/api/uploads` + `<FileUpload />`)**: validasi ukuran hingga 5 MB lewat `UploadedFile`, sanitasi nama file, dan isolasi direktori per pengguna.
- **Real-time Snapshot & Monitor (`/api/realtime/snapshot`, `/admin/monitor`)**: memantau kesehatan database, antrean `jobs`/`failed_jobs`, dan plugin aktif secara langsung.

### Full-Stack CRUD, Auth Lanjutan & UI Kit
- **`taoh make:crud <Nama>`**: satu perintah untuk menghasilkan Model, Migration, Factory, Policy, CRUD Handler, Redux Slice, dan halaman React.
- **Profil, Ubah Password & Personal Access Tokens (`/settings/profile`)**: dukungan token API berbasis SHA-256 (`taoh::hash::sha256_hex`) untuk klien mobile/CLI.
- **Manajemen User–Role RBAC & UI Kit**: komponen `DataTable`, `Modal`, `FormField`, dan `ToastContainer` siap pakai serta toggle penugasan role pengguna di `/admin/rbac`.

### Type-Safety & OpenAPI 3.1
- **`taoh types:generate`**: men-generate otomatis file `resources/js/types/generated.ts` dari struct Rust (`#[taoh::input]`, `#[model]`, `#[derive(Serialize)]`) sehingga perubahan tipe backend langsung terdeteksi oleh TypeScript di frontend.
- **OpenAPI 3.1 (`/api/openapi.json` & `/api/docs`)**: spesifikasi API otomatis disertai explorer ringan bawaan (otomatis disembunyikan di `APP_ENV=production` kecuali `OPENAPI_ENABLED=true`).

### Keamanan, CLI & Starter Kit Full-Stack
- Verifikasi checksum `SHA256SUMS.txt` di installer, middleware `security_headers` + CSP nonce, dan hardening produksi.
- Perintah baru `taoh upgrade`, `taoh doctor`, dan generator `taoh make:model / migration / handler / middleware / job / command`.
- Starter kit lengkap dengan SPA Router, `useFormErrors` (`422`), Auth UI (`/login`, `/register`, `/dashboard`), Manajemen RBAC (`/admin/rbac`), serta `Dockerfile` & `docker-compose.yml`.
