# Changelog & Catatan Kebaruan

Daftar pembaruan yang disiapkan untuk rilis berikutnya dari **Taoh Framework**.

## Versi Berikutnya (Unreleased)

### Type-Safety & OpenAPI 3.1
- **`taoh types:generate`**: men-generate otomatis file `resources/js/types/generated.ts` dari struct Rust (`#[taoh::input]`, `#[model]`, `#[derive(Serialize)]`) sehingga perubahan tipe backend langsung terdeteksi oleh TypeScript di frontend.
- **OpenAPI 3.1 (`/api/openapi.json` & `/api/docs`)**: spesifikasi API otomatis disertai explorer ringan bawaan (otomatis disembunyikan di `APP_ENV=production` kecuali `OPENAPI_ENABLED=true`).

### Keamanan, CLI & Starter Kit Full-Stack
- Verifikasi checksum `SHA256SUMS.txt` di installer, middleware `security_headers` + CSP nonce, dan hardening produksi.
- Perintah baru `taoh upgrade`, `taoh doctor`, dan generator `taoh make:model / migration / handler / middleware / job / command`.
- Starter kit lengkap dengan SPA Router, `useFormErrors` (`422`), Auth UI (`/login`, `/register`, `/dashboard`), Manajemen RBAC (`/admin/rbac`), serta `Dockerfile` & `docker-compose.yml`.
