# Configuration

- [Introduction](#introduction)
- [Environment configuration](#environment-configuration)
    - [Determining the current environment](#determining-the-current-environment)
- [Configuration files](#configuration-files)
    - [Reading environment variables](#reading-environment-variables)
    - [Accessing configuration values](#accessing-configuration-values)
- [Custom configuration sections](#custom-configuration-sections)
- [Debug mode](#debug-mode)
- [Next steps](#next-steps)

<a name="introduction"></a>
## Introduction

Taoh memisahkan nilai konfigurasi antar lingkungan (lokal, staging, produksi) melalui `.env`, sementara struktur konfigurasi yang lebih kompleks dikelola sebagai kode Rust bertipe di direktori `src/config/`. Karena setiap pengaturan memiliki tipe statis, kesalahan penulisan nama field langsung tertangkap saat kompilasi.

<a name="environment-configuration"></a>
## Environment configuration

Variabel environment dibaca dari file `.env` di root proyek. Variabel yang disetel langsung pada sistem operasi atau process manager selalu memiliki prioritas lebih tinggi daripada `.env`.

> [!WARNING]
> File `.env` menyimpan rahasia seperti `APP_KEY` dan kredensial database. Jangan pernah commit `.env` ke repositori Git; gunakan `.env.example` sebagai dokumentasi variabel yang dibutuhkan.

Gunakan tanda kutip ganda untuk nilai yang mengandung spasi, atau tanda kutip tunggal jika nilai mengandung karakter `$`:

```ini
APP_NAME="Sekolah Terpadu"
MAIL_FROM_NAME="${APP_NAME} Admin"
DATABASE_URL='postgres://app:p@ss$word@127.0.0.1/sekolah'
```

<a name="determining-the-current-environment"></a>
### Determining the current environment

Variabel `APP_ENV` menentukan mode berjalan aplikasi (`local`, `testing`, `staging`, `production`). Jika tidak disetel, nilai default-nya adalah `production`.

```rust
use taoh::config::app::Environment;

let env = &taoh::config().app.env;

if env.is_local() {
    // Berjalan di mesin developer...
}

if matches!(env, Environment::Local | Environment::Staging) {
    // Berjalan di local atau staging...
}
```

<a name="configuration-files"></a>
## Configuration files

File konfigurasi di `src/config/` menggunakan atribut `#[config::section]`. Starter kit menyertakan tiga file awal:

- `src/config/cors.rs` — Pengaturan CORS untuk endpoint `api/*`.
- `src/config/database.rs` — Koneksi database default dan tambahan.
- `src/config/services.rs` — Pengaturan layanan pihak ketiga (contoh: `Sentry`).

<a name="reading-environment-variables"></a>
### Reading environment variables

Fungsi `#[config::section]` menerima argumen `&Env` untuk membaca variabel bertipe:

```rust
let lifetime: u64 = env.get("SESSION_LIFETIME").unwrap_or(120);
let domain: Option<String> = env.get("SESSION_DOMAIN");
let api_key: String = env.require("PAYMENT_API_KEY");
```

Jika variabel wajib dari `env.require(...)` kosong atau tipe nilainya tidak valid, aplikasi menolak start dan melaporkan seluruh error konfigurasi sekaligus.

<a name="accessing-configuration-values"></a>
### Accessing configuration values

Baca konfigurasi framework dari mana saja dengan `taoh::config()`:

```rust
let app_name = &taoh::config().app.name;
let is_debug = taoh::config().app.debug;
```

Untuk section kustom Anda sendiri, gunakan extractor `Section<MyConfig>` pada handler atau `taoh::config().section::<MyConfig>()`.

<a name="custom-configuration-sections"></a>
## Custom configuration sections

Tambahkan struct konfigurasi baru di `src/config/services.rs` atau file terpisah di `src/config/`:

```rust
use taoh::config::Section;

#[derive(Debug, Clone, Section)]
pub struct PaymentGateway {
    #[env("PAYMENT_ENDPOINT", default = "https://api.example.com")]
    pub endpoint: String,
    #[env("PAYMENT_SECRET")]
    pub secret: Option<String>,
}
```

Jangan lupa mendeklarasikan modul baru di `src/config/mod.rs`.

<a name="debug-mode"></a>
## Debug mode

Variabel `APP_DEBUG` mengontrol seberapa rinci error server ditampilkan:

- **`APP_DEBUG=true`** (lokal): menampilkan detail error, rantai penyebab, dan lokasi file/baris.
- **`APP_DEBUG=false`** (produksi): menyembunyikan detail internal dan mengembalikan pesan aman `"Server Error"` untuk kegagalan `5xx`.

<a name="next-steps"></a>
## Next steps

- [Directory Structure](structure.md)
- [Architecture & Lifecycle](architecture.md)
- [Deployment](deployment.md)
