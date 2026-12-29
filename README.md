# Taoh Framework

**Taoh** adalah full-stack web framework modern berbasis **Rust** yang menggabungkan backend berperforma tinggi (`taoh::*`) dengan frontend **React 19 + Redux Toolkit + TypeScript + Tailwind CSS v4 + Vite Plus**, serta **RBAC bawaan** dan **arsitektur plugin first-class**.

---

## Untuk Pengguna (Quick Start)

### 1. Instal `taoh-cli` ke `~/.cargo/taoh`

Satu binary mandiri (sudah memuat template starter kit lengkap di dalamnya — tidak perlu clone repositori ini):

**macOS & Linux:**

```bash
curl -fsSL https://raw.githubusercontent.com/barengs/taoh/main/scripts/install.sh | sh
```

**Windows (PowerShell):**

```powershell
irm https://raw.githubusercontent.com/barengs/taoh/main/scripts/install.ps1 | iex
```

Verifikasi instalasi:

```bash
taoh version
```

#### Upgrade `taoh-cli` ke Versi Terbaru

Jalankan ulang perintah installer di atas untuk menimpa binary `~/.cargo/taoh/bin/taoh` secara otomatis. Untuk memasang atau berpindah ke versi tertentu (mis. `v0.2.3`):

```bash
# macOS & Linux
curl -fsSL https://raw.githubusercontent.com/barengs/taoh/main/scripts/install.sh | TAOH_VERSION=v0.2.3 sh
```

```powershell
# Windows (PowerShell)
$env:TAOH_VERSION = "v0.2.3"; irm https://raw.githubusercontent.com/barengs/taoh/main/scripts/install.ps1 | iex
```

Atau via Cargo:

```bash
cargo install --root "$HOME/.cargo/taoh" --git https://github.com/barengs/taoh.git taoh-cli --force
```

> Untuk memperbarui dependensi framework `taoh` pada proyek aplikasi yang sudah ada, jalankan `cargo update -p taoh` di direktori proyek Anda. Detail lengkap tersedia di [Panduan Instalasi & Upgrade](starter/docs/installation.md#upgrading-the-taoh-cli).

### 2. Buat & Jalankan Proyek Pertama

```bash
# Pilih driver database: postgres (default), mysql, atau sqlite
taoh new my-app
# taoh new my-app --db mysql
# taoh new my-app --db sqlite

cd my-app
npm install
taoh key:generate
taoh migrate
taoh db:seed
taoh dev
```

Buka `http://localhost:8000`.

### 3. Perintah CLI Utama

| Perintah | Fungsi |
|---|---|
| `taoh new <nama> [--db postgres\|mysql\|sqlite]` | Membuat aplikasi baru dari starter kit yang tertanam di binary `taoh` |
| `taoh upgrade [--check\|--dry-run\|--version <tag>\|--project\|--project-only]` | Cek/perbarui `taoh-cli` dari GitHub Releases (verifikasi SHA-256) dan opsional sinkronkan tag dependensi `taoh` di `Cargo.toml` proyek |
| `taoh upgrade fix [--check\|--dry-run\|--version <tag>]` | Diagnosis & perbaikan aman/idempoten pasca-upgrade (sinkron versi `taoh*`, bersihkan `public/hot`/cache Vite, sinkron kunci `.env`, cek migrasi & script) |
| `taoh doctor` | Mendiagnosis Rust, Node.js, izin `node_modules`/`~/.npm`, `.env`, dan koneksi DB |
| `taoh dev` | Menjalankan server Rust, queue worker, dan Vite Plus secara paralel |
| `taoh build` | Membangun aset produksi frontend & binary release Rust |
| `taoh test [filter]` | Menjalankan test suite (`cargo test`) |
| `taoh check` | Menjalankan `cargo fmt`, `cargo clippy`, `tsc --noEmit`, dan `vp check` |
| `taoh make:model <Nama> [-m] [-f] [-p] [-s]` | Generate model (+ opsional migration, factory, policy, seeder) |
| `taoh make:seeder / migration / handler / middleware / job / command` | Generator scaffold backend siap pakai |
| `taoh make:crud <Nama>` | Generate full-stack CRUD (Model, Migration, Seeder, Handler, Redux, TanStack Table UI) |
| `taoh make:auth [--jwt]` | Generate scaffolding autentikasi JWT HS256 (service, middleware, API handler, TS client) |
| `taoh make:export / make:import <Nama> --model <Model>` | Generate service ekspor/impor CSV terhubung langsung ke Model beserta validasi per baris |
| `taoh types:generate` | Generate interface TypeScript dari struct Rust (`resources/js/types/generated.ts`) |
| `taoh make:rbac` / `taoh rbac:list` | Scaffold RBAC bawaan & tampilkan daftar role/permission |
| `taoh make:plugin <nama>` / `taoh plugins:list` | Generate plugin baru (`--crate` untuk crate terpisah) & daftar plugin aktif |
| `taoh route:list` / `taoh list` | Inspeksi seluruh route dan perintah console aplikasi |
| `taoh migrate` / `taoh db:seed` | Menjalankan migrasi database dan seeder |

---

## Dokumentasi Pengguna (App Developers)

Dokumentasi web resmi tersedia di **[https://barengs.github.io/taoh](https://barengs.github.io/taoh)** (dibangun otomatis dari [`starter/docs/`](starter/docs/documentation.md) melalui [`docs-site/`](docs-site/README.md)) dan otomatis disertakan pada setiap proyek baru yang dibuat dengan `taoh new`:

- **[Indeks Dokumentasi Pengguna](starter/docs/documentation.md)**
- **Getting Started**: [Installation](starter/docs/installation.md) · [Development](starter/docs/development.md) · [Configuration](starter/docs/configuration.md) · [Directory Structure](starter/docs/structure.md) · [Deployment](starter/docs/deployment.md)
- **Architecture & Basics**: [Architecture & Lifecycle](starter/docs/architecture.md) · [Routing, Handlers & Validation](starter/docs/routing.md)
- **Frontend**: [React, Redux, Tailwind & Vite Plus](starter/docs/frontend.md)
- **Database & Security**: [Database, Migrations & ORM Models](starter/docs/database.md) · [Authentication, Policies & Security](starter/docs/security.md) · [Roles & Permissions (RBAC)](starter/docs/rbac.md)
- **Digging Deeper & Testing**: [Console, Queues, Scheduler & Events](starter/docs/digging-deeper.md) · [Plugin Development](starter/docs/plugins.md) · [Testing](starter/docs/testing.md)

---

## Untuk Kontributor Framework

Ingin ikut mengembangkan inti framework `taoh` (25 crate di `crates/`), menyempurnakan `taoh-cli`, atau merilis binary multi-platform?

Baca dokumentasi khusus kontributor (terpisah dari dokumentasi pengguna):

- **[Panduan Kontribusi (`CONTRIBUTING.md`)](CONTRIBUTING.md)**
- **[Indeks Dokumentasi Kontributor (`docs/contributing/`)](docs/contributing/README.md)**
  - [Arsitektur Workspace 25 Crate & Embedded Starter](docs/contributing/workspace-architecture.md)
  - [Pengembangan Lokal & Pengujian Lintas Database](docs/contributing/local-development.md)
  - [Panduan Rilis & Distribusi Multi-Platform (Windows, macOS, Linux)](docs/contributing/releasing.md)
