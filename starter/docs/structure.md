# Directory Structure

- [Introduction](#introduction)
- [The root directory](#the-root-directory)
- [The `src` directory](#the-src-directory)
- [The `database` directory](#the-database-directory)
- [The `resources` directory](#the-resources-directory)
- [The `tests` directory](#the-tests-directory)
- [Conventions for growing projects](#conventions-for-growing-projects)
- [Next steps](#next-steps)

<a name="introduction"></a>
## Introduction

Struktur proyek starter kit Taoh dirancang datar, mudah diprediksi, dan langsung siap berkembang dari aplikasi kecil hingga sistem berskala besar tanpa lapisan abstraksi yang tidak perlu.

<a name="the-root-directory"></a>
## The root directory

| Berkas / Direktori | Fungsi |
|---|---|
| `Cargo.toml` | Manifest Rust (dependensi `taoh`, `[lib] name = "app"`) |
| `build.rs` | Memberi tahu Cargo agar rebuild saat `database/migrations/` atau `database/schema/` berubah |
| `package.json` | Skrip `dev`, `build`, `types:check`, `check` serta dependensi React/Redux/Tailwind/Vite Plus |
| `vite.config.ts` | Konfigurasi Vite Plus, plugin React & Tailwind v4, alias `@`, lint & formatter |
| `tsconfig.json` | Pengaturan TypeScript strict mode & path alias `@/*` |
| `.env` / `.env.example` | Konfigurasi environment lokal dan template variabel |
| `public/` | Berkas statis publik (`favicon.ico`, `robots.txt`) dan hasil build produksi (`public/build/`) |
| `storage/` | Penyimpanan file lokal (`storage/app/`) dan file log (`storage/logs/`) |
| `docs/` | Dokumentasi pengembang proyek |

<a name="the-src-directory"></a>
## The `src` directory

```text
src/
├── main.rs              # Entry point binary + allocator global `mimalloc`
├── lib.rs               # Deklarasi modul library `app`
├── app.rs               # Perakitan aplikasi (`Application::configure()`)
├── testing.rs           # Harness testing dengan override env & `refresh_database()`
├── config/              # Config sections (`cors.rs`, `database.rs`, `services.rs`)
├── console/             # Command CLI kustom (`inspire.rs`) & jadwal task (`mod.rs`)
├── events/              # Domain events (`#[derive(Event)]`)
├── listeners/           # Listener async (`#[listener]`)
├── http/
│   ├── handlers/        # Handler HTTP tipis (`spa.rs`, `app_info.rs`, resource CRUD)
│   └── middleware/      # Middleware kustom
├── models/              # Model ORM, policy, dan factory (`user.rs`)
├── plugins/             # Plugin lokal aplikasi (`system_info.rs`)
└── routes/              # Definisi route (`web.rs`, `api.rs`, `channels.rs`)
```

<a name="the-database-directory"></a>
## The `database` directory

- `database/migrations/` — Migrasi skema database berbasis Rust yang dieksekusi berurutan sesuai prefix timestamp.
- `database/schema/` — Opsional: dump schema SQL untuk mempercepat bootstrap migrasi.
- `database/seeders/` — Seeder data awal (`mod.rs`) yang dieksekusi oleh `taoh db:seed`.

<a name="the-resources-directory"></a>
## The `resources` directory

```text
resources/
├── css/
│   └── app.css          # Entry point Tailwind CSS v4 (`@import 'tailwindcss'`)
├── views/
│   └── app.html         # Root HTML shell untuk SPA React
└── js/
    ├── app.tsx          # Entry point React 19 + Redux Provider + event `taoh:restarted`
    ├── components/      # Komponen bersama & `AppShell.tsx` (SPA router)
    ├── pages/           # Halaman utama (`Welcome.tsx`, `Error.tsx`)
    ├── plugins/         # Registry plugin frontend (`types.ts`, `registry.ts`)
    ├── services/        # Client HTTP bertipe (`api.ts`)
    ├── store/           # Konfigurasi Redux Toolkit (`index.ts`, `hooks.ts`, `slices/`)
    ├── types/           # Definisi tipe TypeScript bersama (`app.ts`)
    └── welcome/         # Komponen grafis halaman selamat datang
```

<a name="the-tests-directory"></a>
## The `tests` directory

Berisi feature test HTTP yang menggunakan `#[taoh::test]` dan mengimpor kode aplikasi melalui crate `app::*`:

- `tests/api.rs` — Pengujian endpoint JSON (`/api/version`, `/api/bootstrap`, `404` API).
- `tests/spa.rs` — Pengujian SPA shell (`GET /`), SPA fallback, dan healthcheck (`/up`).
- `tests/plugins.rs` — Pengujian registrasi `PluginRegistry` dan endpoint plugin.

<a name="conventions-for-growing-projects"></a>
## Conventions for growing projects

Seiring bertambahnya fitur aplikasi, tambahkan folder domain berikut sesuai kebutuhan:

- `src/actions/` — Fungsi async reusable untuk operasi bisnis multi-langkah (mis. `actions::students::enroll(...)`).
- `src/jobs/` — Queued background jobs (`#[job]`).
- `src/mail/` & `src/notifications/` — Email dan notifikasi multi-kanal.
- `src/services/` — Klien API eksternal atau layanan domain yang didaftarkan ke container.
- `resources/js/layouts/` — Layout halaman bersama untuk SPA React.

<a name="next-steps"></a>
## Next steps

- [Architecture & Lifecycle](architecture.md)
- [Routing, Handlers & Validation](routing.md)
- [Plugin Development](plugins.md)
