# Dokumentasi Kontributor Taoh Framework

Direktori ini berisi panduan internal untuk pengembang inti (*core maintainers* & kontributor) framework **Taoh**. File di bawah `docs/contributing/` **tidak** disalin ke proyek aplikasi pengguna saat menjalankan `taoh new`.

## Daftar Panduan Kontributor

1. **[Arsitektur Workspace (`workspace-architecture.md`)](workspace-architecture.md)** — Peta seluruh 25 crate di `crates/`, pola facade `extern crate self as taoh;`, sistem plugin `taoh::plugin`, RBAC `taoh::rbac`, dan mekanisme embed `starter/` di `crates/taoh-cli/build.rs`.
2. **[Pengembangan Lokal & Testing (`local-development.md`)](local-development.md)** — Setup workspace lokal, menguji `taoh new --taoh-path`, menjalankan unit & integration test lintas crate, dan verifikasi driver PostgreSQL / MySQL / SQLite.
3. **[Rilis & Distribusi Multi-Platform (`releasing.md`)](releasing.md)** — Proses tagging versi semver, pipeline GitHub Actions (`.github/workflows/release.yml`), 5 target OS/arsitektur, `SHA256SUMS.txt`, installer `install.sh`/`install.ps1`, serta distribusi ke crates.io, Homebrew, Scoop/Winget, atau self-hosted.

> Mencari panduan cara **memakai** Taoh untuk membangun aplikasi? Lihat **[Dokumentasi Pengguna (`starter/docs/documentation.md`)](../../starter/docs/documentation.md)**.
