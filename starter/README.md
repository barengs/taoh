# Taoh Starter Kit

Selamat datang di **Taoh Starter Kit** — pondasi aplikasi web full-stack modern yang memadukan **backend Rust (`taoh`)** berperforma tinggi dengan **frontend React 19 + Redux Toolkit + TypeScript + Tailwind CSS v4 + Vite Plus**, lengkap dengan **arsitektur plugin modular**.

---

## Fitur Utama

- **Backend Rust Ekspresif (`taoh`)**: Routing terstruktur (`web`, `api`, `channels`), validasi deklaratif (`#[taoh::input]`, `#[taoh::query]`), middleware, dependency injection container, CORS, serta healthcheck `/up`.
- **Database ORM & Migrasi**: Schema builder bertipe, model `#[model]`, factory `#[factory]`, seeder `#[seeder]`, autentikasi session, dan dukungan PostgreSQL / Redis / SQS.
- **Frontend Modern**: React 19, Redux Toolkit (`@reduxjs/toolkit` + `react-redux`), TypeScript strict mode, Tailwind CSS v4, dan Vite Plus (`vp`) untuk dev server, linting, formatting, serta production build super cepat.
- **Sistem Plugin First-Class**: Trait `taoh::plugin::Plugin`, registry otomatis `PluginRegistry`, generator CLI `taoh make:plugin`, inspeksi `taoh plugins:list`, serta ekstensi route/navigasi frontend.
- **Console, Queue, Scheduler & Events**: Command CLI custom (`#[command]`), penjadwalan (`#[schedule::tasks]`), background job worker (`taoh queue:work`), dan event-listener async.
- **Pengujian Terisolasi**: Feature test HTTP in-process menggunakan `#[taoh::test]` dengan isolasi database otomatis.

---

## Instalasi `taoh-cli` (Otomatis ke `~/.cargo/taoh`)

Jalankan **satu perintah** sesuai sistem operasi Anda. Installer otomatis mengunduh binary `taoh` yang sesuai, memasangnya langsung ke **`~/.cargo/taoh/bin`** (`%USERPROFILE%\.cargo\taoh\bin` di Windows), dan mendaftarkannya ke `PATH` tanpa konfigurasi manual:

### macOS & Linux

```bash
curl -fsSL https://raw.githubusercontent.com/barengs/taoh/main/scripts/install.sh | sh
```

### Windows (PowerShell)

```powershell
irm https://raw.githubusercontent.com/barengs/taoh/main/scripts/install.ps1 | iex
```

### Alternatif via Cargo (Semua Platform)

Jika Anda sudah memiliki Rust/Cargo dan ingin memasang langsung ke `~/.cargo/taoh`:

```bash
# macOS / Linux
cargo install --root "$HOME/.cargo/taoh" --git https://github.com/barengs/taoh.git taoh-cli
export PATH="$HOME/.cargo/taoh/bin:$PATH"
```

```powershell
# Windows (PowerShell)
cargo install --root "$HOME\.cargo\taoh" --git https://github.com/barengs/taoh.git taoh-cli
```

Pastikan CLI sudah siap:

```bash
taoh version
```

### Upgrade `taoh-cli`

Jalankan ulang installer untuk menimpa binary di `~/.cargo/taoh/bin` dengan versi terbaru:

```bash
# macOS & Linux (versi terbaru)
curl -fsSL https://raw.githubusercontent.com/barengs/taoh/main/scripts/install.sh | sh

# macOS & Linux (versi tertentu, mis. v0.2.3)
curl -fsSL https://raw.githubusercontent.com/barengs/taoh/main/scripts/install.sh | TAOH_VERSION=v0.2.3 sh
```

```powershell
# Windows PowerShell (versi terbaru)
irm https://raw.githubusercontent.com/barengs/taoh/main/scripts/install.ps1 | iex

# Windows PowerShell (versi tertentu, mis. v0.2.3)
$env:TAOH_VERSION = "v0.2.3"; irm https://raw.githubusercontent.com/barengs/taoh/main/scripts/install.ps1 | iex
```

Jika memasang via Cargo, tambahkan flag `--force` (`--tag v0.2.3` opsional untuk versi tertentu):

```bash
cargo install --root "$HOME/.cargo/taoh" --git https://github.com/barengs/taoh.git taoh-cli --force
```

Verifikasi dengan `taoh version`. Untuk memperbarui crate `taoh` pada proyek yang sudah ada, jalankan `cargo update -p taoh` di direktori proyek Anda.

---

## Quick Start

```bash
# 1. Buat proyek baru (pilih driver: postgres [default], mysql, atau sqlite)
taoh new my-app              # PostgreSQL (default)
# taoh new my-app --db mysql # MySQL / MariaDB
# taoh new my-app --db sqlite # SQLite
cd my-app

# 2. Salin & sesuaikan konfigurasi environment (jika belum ada .env)
cp .env.example .env

# 3. Instal dependensi frontend
npm install

# 4. Generate APP_KEY & jalankan migrasi database
taoh key:generate
taoh migrate
taoh db:seed

# 5. Jalankan server pengembangan (Rust server + queue worker + Vite Plus)
taoh dev
```

Buka browser di `http://localhost:8000`.

---

## Perintah CLI `taoh`

| Perintah | Deskripsi |
|---|---|
| `taoh new <nama> [--db postgres\|mysql\|sqlite]` | Membuat proyek aplikasi Taoh baru dengan driver database pilihan |
| `taoh dev` | Menjalankan Rust server, queue worker, dan Vite Plus dev server bersamaan |
| `taoh build` | Membangun aset produksi frontend (`vp build`) dan binary release Rust |
| `taoh test [filter]` | Menjalankan test suite (`cargo test`) |
| `taoh check` | Menjalankan `cargo fmt`, `cargo clippy`, `tsc --noEmit`, dan `vp check` |
| `taoh serve` | Menjalankan HTTP server Rust saja |
| `taoh list` | Menampilkan seluruh perintah console yang terdaftar di aplikasi |
| `taoh route:list` | Menampilkan daftar seluruh route web, API, dan broadcast |
| `taoh plugins:list` | Menampilkan daftar seluruh plugin aktif (`--json` untuk output JSON) |
| `taoh make:plugin <nama>` | Membuat kerangka plugin baru (`--crate` untuk crate terpisah) |
| `taoh make:rbac` / `taoh rbac:list` | Scaffold RBAC bawaan & tampilkan daftar role/permission |
| `taoh migrate` | Menjalankan migrasi database |
| `taoh db:seed` | Menjalankan seeder database |
| `taoh queue:work` | Menjalankan background queue worker |
| `taoh key:generate` | Membuat `APP_KEY` enkripsi di `.env` |

---

## Panduan Pengembang (`docs/`)

Seluruh dokumentasi disusun mengikuti gaya dokumentasi resmi (indeks utama di [`docs/documentation.md`](docs/documentation.md)):

- **Getting Started**: [Installation](docs/installation.md) · [Development](docs/development.md) · [Configuration](docs/configuration.md) · [Directory Structure](docs/structure.md) · [Deployment](docs/deployment.md)
- **Architecture & Basics**: [Architecture & Lifecycle](docs/architecture.md) · [Routing, Handlers & Validation](docs/routing.md)
- **Frontend**: [React, Redux, Tailwind & Vite Plus](docs/frontend.md)
- **Database & Security**: [Database, Migrations & ORM Models](docs/database.md) · [Authentication, Policies & Security](docs/security.md) · [Roles & Permissions (RBAC)](docs/rbac.md)
- **Digging Deeper & Testing**: [Console, Queues, Scheduler & Events](docs/digging-deeper.md) · [Plugin Development](docs/plugins.md) · [Testing](docs/testing.md)
