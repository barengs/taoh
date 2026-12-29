# Installation

- [Meet Taoh](#meet-taoh)
- [Creating an application](#creating-an-application)
    - [Installing the Taoh CLI](#installing-the-taoh-cli)
    - [Upgrading the Taoh CLI](#upgrading-the-taoh-cli)
    - [Resolving PATH conflicts](#resolving-path-conflicts)
    - [Creating your application](#creating-your-application)
    - [Databases and migrations](#databases-and-migrations)
    - [Running the application](#running-the-application)
- [Running in production](#running-in-production)
    - [Health checks](#health-checks)
- [Next steps](#next-steps)

<a name="meet-taoh"></a>
## Meet Taoh

> [!NOTE]
> Taoh dirancang sebagai framework web full-stack modern yang siap pakai sejak hari pertama — menggabungkan kecepatan serta keamanan tipe Rust di sisi server dengan produktivitas React 19, Redux Toolkit, TypeScript, Tailwind CSS v4, dan Vite Plus di sisi klien.

Taoh adalah full-stack web application framework berbasis Rust. Di dalamnya sudah tersedia routing, middleware, sesi, validasi, database ORM, migrasi, antrean background job, sistem plugin modular, serta utilitas pengujian sehingga Anda dapat langsung fokus membangun logika bisnis aplikasi.

Taoh dibangun di atas [Axum](https://docs.rs/axum) dan [Tokio](https://tokio.rs), memberikan fondasi sepenuhnya asinkron: sejumlah kecil thread mampu melayani ribuan request bersamaan tanpa saling memblokir saat menunggu query database atau panggilan HTTP eksternal. Di atas fondasi tersebut, Taoh menambahkan pengalaman pengembangan full-stack yang terstruktur dan konsisten.

<a name="creating-an-application"></a>
## Creating an application

Sebelum membuat aplikasi Taoh pertama Anda, pastikan **Rust**, **Node.js**, dan **Git** sudah terpasang di mesin Anda.

Taoh membutuhkan **Rust 1.99 atau lebih baru**. Jika Anda belum memasang Rust, instal melalui [rustup](https://rustup.rs), installer resmi Rust:

```shell
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Di Windows, unduh installer dari [rustup.rs](https://rustup.rs). Jika Rust sudah terpasang, jalankan `rustup update` untuk memperbarui ke rilis stabil terbaru.

Frontend aplikasi dibangun dengan **Node.js** (`22.18+` atau `24.x`). Unduh rilis LTS dari [situs resmi Node.js](https://nodejs.org/en/download). Sebagian besar sistem sudah memiliki Git; jika belum, pasang melalui [git-scm.com](https://git-scm.com/downloads).

<a name="installing-the-taoh-cli"></a>
### Installing the Taoh CLI

**Taoh CLI** (`taoh`) digunakan untuk membuat proyek baru, men-generate plugin, serta menjalankan seluruh perintah aplikasi Anda.

Pada **macOS dan Linux**, instal langsung ke `~/.cargo/taoh/bin` dengan satu perintah:

```shell
curl -fsSL https://raw.githubusercontent.com/barengs/taoh/main/scripts/install.sh | sh
```

Pada **Windows (PowerShell)**, jalankan perintah berikut:

```powershell
irm https://raw.githubusercontent.com/barengs/taoh/main/scripts/install.ps1 | iex
```

Alternatif via Cargo (berlaku untuk macOS, Linux, dan Windows):

```shell
cargo install --root "$HOME/.cargo/taoh" --git https://github.com/barengs/taoh.git taoh-cli
```

Installer otomatis meletakkan binary `taoh` di `~/.cargo/taoh/bin` (`%USERPROFILE%\.cargo\taoh\bin` di Windows) dan mendaftarkannya ke `PATH`. Buka terminal baru lalu verifikasi instalasi:

```shell
taoh version
```

<a name="upgrading-the-taoh-cli"></a>
### Upgrading the Taoh CLI

Cara tercepat untuk memeriksa atau memperbarui `taoh-cli` adalah langsung menjalankan perintah bawaan (otomatis mengunduh rilis dan memverifikasi checksum `SHA256SUMS.txt`):

```shell
taoh upgrade                               # Upgrade ke rilis terbaru
taoh upgrade --check                       # Cek versi terbaru tanpa memasang
taoh upgrade --dry-run                     # Pratinjau aksi upgrade tanpa mengubah file
taoh upgrade --version v0.3.0              # Pindah ke versi spesifik
taoh upgrade --project                     # Upgrade CLI sekaligus sinkronkan tag `taoh` di Cargo.toml proyek
taoh upgrade --project-only --version v0.3.0 # Hanya sinkronkan Cargo.toml proyek tanpa install ulang CLI
```

Jika terjadi kendala setelah upgrade, jalankan subcommand perbaikan otomatis yang aman dan idempoten:

```shell
taoh upgrade fix                 # Diagnosis & perbaiki masalah pasca-upgrade secara otomatis
taoh upgrade fix --check         # Hanya diagnosis (keluar non-zero jika ada masalah yang bisa diperbaiki otomatis)
taoh upgrade fix --dry-run       # Pratinjau perbaikan tanpa mengubah file
taoh upgrade fix --version v0.3.0 # Selaraskan dependensi `taoh` / `taoh-*` ke versi target
```

`taoh upgrade fix` menangani perbaikan aman seperti menyelaraskan versi/tag crate `taoh-*` yang tidak seragam di `Cargo.toml`, menghapus penanda HMR usang (`public/hot`) dan cache `node_modules/.vite`, serta menambahkan kunci baru dari `.env.example` ke `.env` tanpa menimpa konfigurasi Anda. Hal yang membutuhkan keputusan pengguna (mis. `cargo update -p taoh`, `taoh migrate`, `taoh key:generate`, `npm install`, atau `APP_DEBUG=false` di produksi) dilaporkan sebagai bagian `[MANUAL]`.

Anda juga bisa menjalankan ulang installer secara manual — binary di `~/.cargo/taoh/bin` akan otomatis ditimpa tanpa mengubah konfigurasi `PATH`:

**macOS & Linux (versi terbaru):**

```shell
curl -fsSL https://raw.githubusercontent.com/barengs/taoh/main/scripts/install.sh | sh
```

**Windows PowerShell (versi terbaru):**

```powershell
irm https://raw.githubusercontent.com/barengs/taoh/main/scripts/install.ps1 | iex
```

**Upgrade atau pindah ke versi tertentu (mis. `v0.2.3`):**

```shell
# macOS & Linux
curl -fsSL https://raw.githubusercontent.com/barengs/taoh/main/scripts/install.sh | TAOH_VERSION=v0.2.3 sh
```

```powershell
# Windows (PowerShell)
$env:TAOH_VERSION = "v0.2.3"; irm https://raw.githubusercontent.com/barengs/taoh/main/scripts/install.ps1 | iex
```

**Upgrade melalui Cargo (semua platform):**

```shell
# macOS & Linux (tambahkan --tag v0.2.3 untuk versi tertentu)
cargo install --root "$HOME/.cargo/taoh" --git https://github.com/barengs/taoh.git taoh-cli --force
```

```powershell
# Windows (PowerShell)
cargo install --root "$HOME\.cargo\taoh" --git https://github.com/barengs/taoh.git taoh-cli --force
```

Pastikan versi terbaru sudah aktif:

```shell
taoh version
```

> [!NOTE]
> Meng-upgrade `taoh-cli` memperbarui binary CLI beserta template bawaan untuk perintah `taoh new` dan generator lainnya. Untuk memperbarui crate framework `taoh` pada proyek yang sudah ada, jalankan `cargo update -p taoh` di dalam direktori proyek Anda (atau perbarui `tag` pada dependensi `taoh` di `Cargo.toml` lalu jalankan `cargo update`).

<a name="resolving-path-conflicts"></a>
### Resolving PATH conflicts

Jika perintah `taoh version` tidak dikenali atau memanggil binary lain, periksa lokasi binary pada `PATH` Anda:

- **macOS / Linux**: `which -a taoh`
- **Windows (PowerShell)**: `Get-Command taoh -All`

Pastikan direktori `~/.cargo/taoh/bin` berada pada `PATH` di profil shell Anda (`~/.zshrc`, `~/.bashrc`, atau `~/.profile`):

```shell
export PATH="$HOME/.cargo/taoh/bin:$PATH"
```

Setelah menyimpan profil shell, buka terminal baru dan jalankan `taoh version` kembali.

<a name="creating-your-application"></a>
### Creating your application

Buat aplikasi baru dengan perintah `taoh new`:

```shell
taoh new example-app               # PostgreSQL (default)
# taoh new example-app --db mysql  # MySQL / MariaDB
# taoh new example-app --db sqlite # SQLite
cd example-app
npm install
```

Perintah `taoh new` menyiapkan proyek lengkap di direktori `example-app`, menyalin `.env` awal, serta langsung mengonfigurasi backend Rust (`taoh`), frontend **React 19 + Redux Toolkit + TypeScript + Tailwind CSS v4 + Vite Plus**, contoh plugin aktif, dan seluruh panduan pengembang di `docs/`.

Selanjutnya, buat kunci enkripsi aplikasi (`APP_KEY`) di `.env`:

```shell
taoh key:generate
```

Kunci ini digunakan untuk mengenkripsi cookie dan sesi aplikasi. Jaga kerahasiaannya dan jangan pernah commit file `.env` ke Git. Baca [Configuration](configuration.md) untuk detail pengaturan environment dan file konfigurasi di `src/config/`.

> [!NOTE]
> Crate library aplikasi Anda selalu bernama `app` apa pun nama proyek Anda, sehingga seluruh import internal di `tests/` dimulai dengan `app::`. Untuk mengganti nama proyek, ubah field `name` pada bagian `[package]` di `Cargo.toml`.

<a name="databases-and-migrations"></a>
### Databases and migrations

Aplikasi Anda menyimpan data pengguna, sesi, cache, dan antrean job di database. Secara default, proyek baru menggunakan **PostgreSQL** agar perilaku query, migrasi, dan pengujian lokal identik dengan lingkungan produksi:

```ini
DB_CONNECTION=postgres
DB_HOST=127.0.0.1
DB_PORT=5432
DB_DATABASE=taoh
DB_USERNAME=postgres
DB_PASSWORD=
```

Sesuaikan `DB_DATABASE`, `DB_USERNAME`, dan `DB_PASSWORD` dengan akun PostgreSQL lokal Anda. Anda juga dapat memakai `DB_NAME` / `DB_USER` sebagai alias, atau menyetel `DATABASE_URL` / `DB_URL` jika ingin menggabungkan seluruh kredensial ke satu URL (mis. saat deployment di cloud).

> [!TIP]
> Jika Anda belum memiliki PostgreSQL lokal, Anda dapat memasangnya dengan cepat lewat Homebrew (`brew install postgresql@18`), [Postgres.app](https://postgresapp.com/) (macOS), atau [DBngin](https://dbngin.com/) (macOS & Windows).

Jalankan [migrasi database](database.md#migrations) untuk membuat tabel `users`, `sessions`, `cache`, dan `jobs`:

```shell
taoh migrate
taoh db:seed
```

Jika Anda ingin menggunakan **MySQL / MariaDB** atau **SQLite**, aktifkan fitur `database-mysql` atau `database-sqlite` pada dependensi `taoh` di `Cargo.toml` (atau buat proyek baru dengan `--db mysql` / `--db sqlite`), lalu sesuaikan `.env`:

```ini
# Contoh MySQL / MariaDB
DB_CONNECTION=mysql
DB_HOST=127.0.0.1
DB_PORT=3306
DB_DATABASE=taoh
DB_USERNAME=root
DB_PASSWORD=secret

# Contoh SQLite
DB_CONNECTION=sqlite
DB_DATABASE=storage/app/database.sqlite
```

Taoh otomatis membuat file SQLite jika belum tersedia. Seluruh migrasi bekerja konsisten di PostgreSQL, MySQL, maupun SQLite.

<a name="running-the-application"></a>
### Running the application

Jalankan seluruh lingkungan pengembangan (server Rust, queue worker, dan Vite Plus HMR) secara bersamaan dengan satu perintah:

```shell
taoh dev
```

Setelah aktif, buka `http://127.0.0.1:8000` di browser Anda:
- Saat Anda mengubah kode Rust, migrasi, atau `.env`, backend otomatis dikompilasi ulang dan browser menerima event `taoh:restarted` untuk menyegarkan state Redux secara mulus.
- Saat Anda mengubah file React/TypeScript/CSS di `resources/`, Vite Plus menerapkan Hot Module Replacement (HMR) secara instan.

Anda dapat menjalankan seluruh perintah console aplikasi langsung lewat `taoh`:

```shell
taoh list           # Lihat semua command yang tersedia
taoh route:list     # Lihat semua route web, API, dan broadcast
taoh plugins:list   # Lihat semua plugin yang aktif
```

Untuk memeriksa kualitas kode (formatting, lint, dan typecheck) backend maupun frontend sekaligus:

```shell
taoh check
```

<a name="running-in-production"></a>
## Running in production

Untuk menguji build produksi secara lokal, hentikan dev server lalu bangun aset frontend dan binary release Rust:

```shell
taoh build
./target/release/example-app
```

Perintah `taoh build` menjalankan `npm run build` (`vp build`) ke `public/build/` dan `cargo build --release`. Baca panduan lengkap di [Deployment](deployment.md) sebelum mempublikasikan ke server produksi.

> [!WARNING]
> Sebelum deploy ke produksi, pastikan `APP_ENV=production` dan `APP_DEBUG=false`. Ketika debug mode aktif, pesan error detail, stack trace, dan informasi request dapat terekspos ke publik.

<a name="health-checks"></a>
### Health checks

Load balancer dan layanan monitoring membutuhkan endpoint untuk memastikan aplikasi berjalan normal. Taoh menyediakan endpoint healthcheck bawaan di `/up` (mengembalikan `200 OK` setelah aplikasi selesai boot) yang didaftarkan di `src/app.rs`:

```rust
.with_routing(|routing, _| {
    routing
        .web(routes::web::routes)
        .api(routes::api::routes)
        .channels(routes::channels::routes)
        .health("/up");
})
```

<a name="next-steps"></a>
## Next steps

Setelah aplikasi berjalan dengan lancar, lanjutkan membaca panduan inti berikut:

- [Development](development.md)
- [Configuration](configuration.md)
- [Directory Structure](structure.md)
- [Architecture & Lifecycle](architecture.md)

Siap membangun fitur? Pelajari panduan praktis berikut:

- [Routing, Handlers & Validation](routing.md)
- [Database, Migrations & ORM Models](database.md)
- [Frontend: React, Redux, Tailwind & Vite Plus](frontend.md)
- [Plugin Development](plugins.md)
- [Testing](testing.md)
