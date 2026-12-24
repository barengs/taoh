# Changelog — Catatan Kebaruan Taoh

Seluruh perubahan penting untuk rilis berikutnya dicatat di bawah bagian **Unreleased**.

## [Unreleased]

### Added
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
