# Taoh Framework

**Taoh** adalah full-stack web framework modern berbasis **Rust** yang menggabungkan backend berperforma tinggi (`taoh::*`) dengan frontend **React 19 + Redux Toolkit + TypeScript + Tailwind CSS v4 + Vite Plus**, serta **arsitektur plugin first-class**.

---

## Daftar Isi

- [Fitur Utama](#fitur-utama)
- [Prasyarat Sistem](#prasyarat-sistem)
- [Quick Start](#quick-start)
  - [1. Instalasi `taoh-cli` ke `~/.cargo/taoh`](#1-instalasi-taoh-cli-ke-cargotaoh)
  - [2. Membuat & Menjalankan Aplikasi Pertama](#2-membuat--menjalankan-aplikasi-pertama)
  - [3. Menguji & Mengembangkan Plugin](#3-menguji--mengembangkan-plugin)
  - [4. Ringkasan Perintah CLI `taoh`](#4-ringkasan-perintah-cli-taoh)
- [Struktur Workspace](#struktur-workspace)
- [Panduan Hosting & Distribusi Multi-Platform (Windows, macOS, Linux)](#panduan-hosting--distribusi-multi-platform-windows-macos-linux)
  - [1. Rekomendasi Utama: GitHub + GitHub Releases](#1-rekomendasi-utama-github--github-releases)
  - [2. Distribusi Paket Tambahan per Ekosistem](#2-distribusi-paket-tambahan-per-ekosistem)
  - [3. Cara Merilis Versi Baru untuk Windows, macOS & Linux](#3-cara-merilis-versi-baru-untuk-windows-macos--linux)
  - [4. Opsi Self-Hosted / Private Registry](#4-opsi-self-hosted--private-registry)
- [Dokumentasi Lengkap Pengembang](#dokumentasi-lengkap-pengembang)

---

## Fitur Utama

- **Backend Rust Modular (`crates/taoh*`)**: Routing `web`/`api`/`channels`, resource routes (`resource!`), validasi deklaratif (`#[taoh::input]`, `#[taoh::query]`), middleware, DI container, CORS, migrasi, ORM model (`#[model]`), factory, seeder, queue worker, scheduler, events/listeners, dan healthcheck `/up`.
- **Frontend Modern Terintegrasi**: React 19, Redux Toolkit (`@reduxjs/toolkit` + `react-redux`), TypeScript strict, Tailwind CSS v4, dan Vite Plus (`vp`) dengan hot-reload otomatis `taoh:restarted`.
- **Plugin Architecture First-Class (`taoh::plugin`)**: Trait `Plugin` (`meta`, `config`, `register`, `boot`), `PluginRegistry` di DI container, perintah `taoh plugins:list`, generator `taoh make:plugin`, serta registry plugin frontend.
- **Standalone CLI (`taoh`)**: Satu binary lintas platform (Windows, macOS, Linux) untuk scaffolding proyek, scaffolding plugin, menjalankan dev stack, migrasi, testing, dan build produksi.

---

## Prasyarat Sistem

Sebelum mulai mengembangkan aplikasi Taoh, pastikan perangkat Anda memiliki:

| Komponen | Versi Minimum | Catatan |
|---|---|---|
| **Rust Toolchain** | `1.99+` (`cargo`, `rustfmt`, `clippy`) | Pasang via [rustup.rs](https://rustup.rs) |
| **Node.js & npm** | `22.18+` atau `24.x` | Dibutuhkan oleh Vite Plus & frontend React/Redux |
| **PostgreSQL** | `16+` (disarankan `18`) | Database default untuk aplikasi dan test integrasi |
| **Redis** *(opsional)* | `7+` | Jika memilih driver cache/session/queue Redis |

---

## Quick Start

### 1. Instalasi `taoh-cli` ke `~/.cargo/taoh`

Seluruh installer resmi memasang binary `taoh` langsung ke direktori terisolasi **`~/.cargo/taoh/bin`** (`%USERPROFILE%\.cargo\taoh\bin` di Windows) dan otomatis mendaftarkannya ke `PATH` tanpa konfigurasi manual.

#### macOS & Linux (One-Liner)

```bash
curl -fsSL https://raw.githubusercontent.com/<ORG>/taoh/main/scripts/install.sh | sh
```

#### Windows (PowerShell One-Liner)

```powershell
irm https://raw.githubusercontent.com/<ORG>/taoh/main/scripts/install.ps1 | iex
```

#### Instalasi Langsung dari Source Lokal (Clone Workspace Ini)

Jika Anda sedang mengembangkan langsung dari repositori workspace ini:

```bash
# macOS / Linux
sh ./scripts/install.sh

# Atau langsung via Cargo ke ~/.cargo/taoh
cargo install --root "$HOME/.cargo/taoh" --path crates/taoh-cli --force
export PATH="$HOME/.cargo/taoh/bin:$PATH"
```

```powershell
# Windows (PowerShell)
cargo install --root "$HOME\.cargo	aoh" --path crates	aoh-cli --force
```

Verifikasi instalasi:

```bash
taoh version
# Output: Taoh Framework CLI v0.1.0
```

---

### 2. Membuat & Menjalankan Aplikasi Pertama

```bash
# 1. Buat proyek baru (pilih driver database: postgres [default], mysql, atau sqlite)
taoh new my-app              # PostgreSQL (default)
# taoh new my-app --db mysql # MySQL / MariaDB
# taoh new my-app --db sqlite # SQLite
cd my-app

# 2. Instal dependensi frontend (React 19, Redux Toolkit, Tailwind CSS v4, Vite Plus)
npm install

# 3. Sesuaikan konfigurasi database di .env (dibuat otomatis dari .env.example)
# Contoh PostgreSQL lokal:
# DATABASE_URL=postgres://postgres@127.0.0.1/my_app

# 4. Generate kunci enkripsi aplikasi & jalankan migrasi + seeder
taoh key:generate
taoh migrate
taoh db:seed

# 5. Jalankan seluruh development stack (Rust server + queue worker + Vite Plus)
taoh dev
```

Setelah berjalan:
- Aplikasi SPA tersedia di `http://localhost:8000`
- Healthcheck tersedia di `GET http://localhost:8000/up`
- Bootstrap & API status tersedia di `GET http://localhost:8000/api/bootstrap` dan `GET http://localhost:8000/api/version`

---

### 3. Menguji & Mengembangkan Plugin

```bash
# Lihat seluruh plugin aktif di aplikasi
taoh plugins:list
taoh plugins:list --json

# Buat plugin lokal baru di src/plugins/announcements.rs
taoh make:plugin announcements

# Atau buat plugin sebagai crate Rust independen (siap dibagikan antar proyek)
taoh make:plugin audit-log --crate

# Jalankan seluruh pemeriksaan kualitas & pengujian
taoh check
taoh test
```

---

### 4. Ringkasan Perintah CLI `taoh`

| Perintah | Fungsi |
|---|---|
| `taoh new <nama> [--db postgres\|mysql\|sqlite]` | Membuat proyek Taoh baru lengkap dengan pilihan driver database |
| `taoh dev` | Menjalankan server Rust, queue worker, dan Vite Plus dev server secara paralel |
| `taoh build` | Membangun aset produksi frontend (`vp build`) dan binary release Rust |
| `taoh test [filter]` | Menjalankan test suite (`cargo test`) |
| `taoh check` | Menjalankan `cargo fmt --check`, `cargo clippy -- -D warnings`, `tsc --noEmit`, `vp check` |
| `taoh make:plugin <nama>` | Generate kerangka plugin baru (tambahkan `--crate` untuk crate terpisah) |
| `taoh plugins:list` | Menampilkan tabel plugin aktif (`--json` untuk output JSON) |
| `taoh route:list` | Menampilkan daftar seluruh route web, API, dan broadcast |
| `taoh migrate` / `taoh db:seed` | Menjalankan migrasi database dan seeder |
| `taoh queue:work` | Menjalankan worker pemroses background job |
| `taoh schedule:run` | Menjalankan task terjadwal |
| `taoh key:generate` | Mengisi `APP_KEY` baru pada file `.env` |
| `taoh list` | Menampilkan seluruh perintah console yang terdaftar di aplikasi |

---

## Struktur Workspace

```text
taoh/
├── Cargo.toml                      # Root Cargo workspace (25 crate)
├── README.md                       # Panduan utama framework & distribusi
├── .github/workflows/release.yml   # CI/CD build & rilis binary Windows, macOS, Linux
├── scripts/
│   ├── install.sh                  # Installer otomatis macOS & Linux -> ~/.cargo/taoh/bin
│   └── install.ps1                 # Installer otomatis Windows -> %USERPROFILE%\.cargo	aohin
├── crates/
│   ├── taoh/                       # Crate utama framework (`taoh::*`, `taoh::plugin`)
│   ├── taoh-cli/                   # Binary CLI standalone `taoh`
│   ├── taoh-core/                  # Config, DI container, context, errors, time, crypt
│   ├── taoh-http/                  # Routing, middleware, validation, session, views, auth
│   ├── taoh-database/              # Schema migrations, query builder, ORM models, factories
│   ├── taoh-console/               # CLI commands, terminal output, prompts, tables
│   ├── taoh-cache/                 # Cache drivers & rate limiting
│   ├── taoh-queue/                 # Background jobs, batches, chains & workers
│   ├── taoh-workflow/              # Durable workflows
│   ├── taoh-events/                # Event dispatcher & broadcasting
│   ├── taoh-notifications/         # Mail, SMS, Slack & notifications
│   ├── taoh-schedule/              # Task scheduler & process runner
│   ├── taoh-redis/                 # Named Redis connections & pub/sub
│   ├── taoh-client/                # Typed async HTTP client
│   ├── taoh-feature/               # Feature flags
│   ├── taoh-search/                # Full-text model search
│   ├── taoh-vite/                  # Integrasi manifest & HMR Vite Plus
│   └── taoh-*-macros/              # 7 crate procedural macros (`#[taoh::*]`)
└── starter/                        # Starter kit lengkap + dokumentasi `starter/docs/`
```

---

## Panduan Hosting & Distribusi Multi-Platform (Windows, macOS, Linux)

Agar pengguna di **Windows, macOS (Apple Silicon & Intel), dan Linux (x86_64 & ARM64)** dapat mengunduh serta menginstal `taoh` secara otomatis hanya dengan satu perintah, berikut tempat terbaik menyimpan dan mendistribusikan proyek ini.

### 1. Rekomendasi Utama: GitHub + GitHub Releases

Simpan seluruh repositori workspace `taoh/` ini di **GitHub** (misalnya `https://github.com/<ORG>/taoh`).

**Mengapa GitHub + GitHub Releases paling ideal:**
- Gratis untuk repositori publik dengan CDN global cepat untuk semua OS.
- Workflow [`.github/workflows/release.yml`](.github/workflows/release.yml) sudah tersedia di proyek ini untuk mengompilasi binary native secara otomatis pada 5 target sekaligus:
  - **macOS Apple Silicon**: `taoh-aarch64-apple-darwin.tar.gz`
  - **macOS Intel**: `taoh-x86_64-apple-darwin.tar.gz`
  - **Linux x86_64**: `taoh-x86_64-unknown-linux-gnu.tar.gz`
  - **Linux ARM64**: `taoh-aarch64-unknown-linux-gnu.tar.gz`
  - **Windows x86_64**: `taoh-x86_64-pc-windows-msvc.zip`
  - Plus file verifikasi integritas **`SHA256SUMS.txt`**.
- Skrip [`scripts/install.sh`](scripts/install.sh) dan [`scripts/install.ps1`](scripts/install.ps1) otomatis membaca URL GitHub Releases dan langsung memasang binary ke `~/.cargo/taoh/bin`.

### 2. Distribusi Paket Tambahan per Ekosistem

Selain GitHub Releases (wajib sebagai sumber utama binary), Anda dapat menambahkan kanal berikut agar pengguna makin nyaman:

| Platform / Kanal | Target Pengguna | Cara Instalasi Pengguna | Kebutuhan Setup |
|---|---|---|---|
| **GitHub Releases** *(Utama)* | Windows, macOS, Linux | `curl ... \| sh` / `irm ... \| iex` | Push tag `v0.1.0` (workflow sudah siap) |
| **crates.io** | Semua OS (Rustaceans) | `cargo install --root ~/.cargo/taoh taoh-cli` | Publikasikan crate `taoh-*` & `taoh-cli` dengan `cargo publish` |
| **Homebrew Tap** | macOS & Linux | `brew install <org>/tap/taoh` | Buat repo `homebrew-tap` berisi `Formula/taoh.rb` yang menunjuk tarball GitHub Releases |
| **Scoop / Winget** | Windows | `scoop install taoh` / `winget install <Org>.Taoh` | Buat manifest JSON/YAML yang menunjuk `.zip` GitHub Releases |
| **GitHub Container Registry (GHCR)** | Docker / CI | `docker run ghcr.io/<org>/taoh` | Opsional untuk lingkungan CI tanpa Rust lokal |

### 3. Cara Merilis Versi Baru untuk Windows, macOS & Linux

1. **Inisialisasi Git & push ke GitHub**:
   ```bash
   cd /path/ke/taoh
   git init -b main
   git add .
   git commit -m "Initial release of Taoh Framework v0.1.0"
   git remote add origin https://github.com/<ORG>/taoh.git
   git push -u origin main
   ```
2. **Ganti placeholder `<ORG>`** di `scripts/install.sh`, `scripts/install.ps1`, `README.md`, dan `starter/README.md` dengan nama organisasi/username GitHub Anda (misal `taoh-rs`).
3. **Buat & push tag rilis**:
   ```bash
   git tag v0.1.0
   git push origin v0.1.0
   ```
4. **GitHub Actions otomatis bekerja**: Workflow `.github/workflows/release.yml` langsung membangun binary untuk Windows, macOS (arm64 & x86_64), dan Linux (x86_64 & arm64), membuat `SHA256SUMS.txt`, dan menerbitkan halaman **GitHub Release `v0.1.0`**.
5. **Pengguna langsung menginstal dengan satu perintah** — tanpa perlu mengonfigurasi `PATH` atau kompilasi manual.

### 4. Opsi Self-Hosted / Private Registry

Jika proyek ini bersifat internal perusahaan atau private:
- **GitLab / Gitea / Forgejo Releases**: Gunakan skrip `install.sh` / `install.ps1` dengan mengarahkan URL download ke endpoint Releases internal Anda.
- **Object Storage + CDN (Cloudflare R2 / AWS S3 / MinIO)**: Upload arsip hasil build dari CI ke bucket publik/terproteksi (misal `https://downloads.domain-anda.com/taoh/v0.1.0/taoh-<target>.tar.gz`) dan arahkan URL pada skrip installer.
- **Private Cargo Registry (Kellnr / Cloudsmith / JFrog Artifactory)**: Simpan crate `taoh-*` secara privat bila tidak ingin dipublikasikan ke `crates.io`.

---

## Dokumentasi Lengkap Pengembang

Dokumentasi lengkap di dalam starter kit disusun bergaya buku panduan resmi — mulai dari instalasi hingga pengembangan plugin dan deployment produksi:

- [Indeks Dokumentasi (`starter/docs/documentation.md`)](starter/docs/documentation.md)
- [Starter Kit README (`starter/README.md`)](starter/README.md)
- **Getting Started**: [Installation](starter/docs/installation.md) · [Development](starter/docs/development.md) · [Configuration](starter/docs/configuration.md) · [Directory Structure](starter/docs/structure.md) · [Deployment](starter/docs/deployment.md)
- **Core & Frontend**: [Architecture & Lifecycle](starter/docs/architecture.md) · [Routing, Handlers & Validation](starter/docs/routing.md) · [Frontend (React + Redux + Tailwind + Vite Plus)](starter/docs/frontend.md)
- **Data, Security & Extensions**: [Database & ORM Models](starter/docs/database.md) · [Authentication & Security](starter/docs/security.md) · [Console, Queues & Events](starter/docs/digging-deeper.md) · [Plugin Development](starter/docs/plugins.md) · [Testing](starter/docs/testing.md)
