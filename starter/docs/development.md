# Development

- [Introduction](#introduction)
- [Running the development stack](#running-the-development-stack)
    - [Running processes individually](#running-processes-individually)
    - [Auto-reload and state refresh](#auto-reload-and-state-refresh)
- [Inspecting your application](#inspecting-your-application)
- [Code quality and formatting](#code-quality-and-formatting)
- [Next steps](#next-steps)

<a name="introduction"></a>
## Introduction

Taoh dirancang agar siklus edit-simpan-lihat berjalan cepat untuk backend Rust maupun frontend React/TypeScript. Seluruh skrip pengembangan dikoordinasikan melalui `taoh` CLI dan `package.json`.

<a name="running-the-development-stack"></a>
## Running the development stack

Jalankan seluruh stack pengembangan dari root proyek:

```shell
taoh dev
```

Perintah ini menjalankan tiga proses paralel melalui `concurrently`:

| Proses | Perintah | Fungsi |
|---|---|---|
| `server` | `npm run dev:server` | Mengawasi `src/`, `database/`, `Cargo.toml`, `.env` via `nodemon` dan menjalankan `cargo run` |
| `queue` | `npm run dev:queue` | Menjalankan background worker `cargo run --quiet -- queue:work` |
| `vite` | `npm run dev:vite` | Menjalankan Vite Plus (`vp dev`) untuk HMR React & Tailwind CSS v4 |

<a name="running-processes-individually"></a>
### Running processes individually

Jika Anda ingin menjalankan proses secara terpisah di beberapa tab terminal:

```shell
npm run dev:server
npm run dev:queue
npm run dev:vite
```

Atau jalankan server HTTP Rust secara langsung tanpa watcher:

```shell
taoh serve --host 127.0.0.1 --port 8000
```

<a name="auto-reload-and-state-refresh"></a>
### Auto-reload and state refresh

Saat `APP_DEBUG=true` dan Vite dev server aktif, backend Taoh menyediakan endpoint live-reload internal di `/_taoh/reload`. Ketika kode Rust selesai dikompilasi ulang dan server menyala kembali, browser menerima custom event `taoh:restarted`.

Di `resources/js/app.tsx`, event ini ditangani untuk menyegarkan state Redux secara otomatis tanpa kehilangan konteks halaman:

```ts
if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('taoh:restarted', (event) => {
        event.preventDefault();
        void store.dispatch(fetchAppBootstrap());
    });
}
```


<a name="inspecting-your-application"></a>
## Inspecting your application

Gunakan perintah inspeksi bawaan CLI untuk memverifikasi kondisi aplikasi Anda:

```shell
taoh list                    # Seluruh command console yang terdaftar
taoh route:list              # Seluruh route beserta method & handler
taoh route:list --path=api   # Filter route berdasarkan path
taoh route:list --json       # Output JSON untuk skrip otomasi
taoh plugins:list            # Seluruh plugin yang aktif
taoh migrate:status          # Status migrasi database
```

<a name="code-quality-and-formatting"></a>
## Code quality and formatting

Jalankan seluruh pemeriksaan backend & frontend dalam satu perintah sebelum commit:

```shell
taoh check
```

Atau jalankan masing-masing secara spesifik:

```shell
# Backend Rust
cargo fmt
cargo clippy --all-targets -- -D warnings
taoh test

# Frontend TypeScript / React / Tailwind
npm run types:check   # tsc --noEmit
npm run check         # vp check (lint + format + type-aware checks)
npm run check:fix     # Perbaiki format & lint otomatis
```

> [!TIP]
> Profil `[profile.dev]` menggunakan `debug = "line-tables-only"` dan mematikan debug info untuk dependensi pihak ketiga agar kompilasi inkremental jauh lebih cepat sambil tetap mempertahankan informasi file & baris pada backtrace.

<a name="next-steps"></a>
## Next steps

- [Configuration](configuration.md)
- [Directory Structure](structure.md)
- [Routing, Handlers & Validation](routing.md)
