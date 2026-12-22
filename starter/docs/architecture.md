# Architecture & Lifecycle

- [Introduction](#introduction)
- [Request lifecycle](#request-lifecycle)
- [Application boot phases](#application-boot-phases)
- [Service container](#service-container)
    - [Registering services](#registering-services)
    - [Resolving services](#resolving-services)
- [The Context](#the-context)
- [SPA bootstrap and Redux hydration](#spa-bootstrap-and-redux-hydration)
- [Next steps](#next-steps)

<a name="introduction"></a>
## Introduction

Memahami cara Taoh menyusun aplikasi, menangani request, dan menjembatani backend Rust dengan frontend React + Redux akan mempermudah Anda merancang fitur maupun plugin baru secara bersih.

<a name="request-lifecycle"></a>
## Request lifecycle

```text
Browser / API Client
   │
   ├── GET / atau GET /<rute-spa>
   │      └── web middleware (cookie, session, CSRF)
   │          └── handlers::spa::show
   │              └── Render resources/views/app.html
   │                  ├── {{ head() }}, {{ vite_react_refresh() }}, {{ vite("resources/js/app.tsx") }}
   │                  ├── <div id="root"></div>
   │                  └── window.__APP_BOOTSTRAP__ = {{ bootstrap|js }}
   │
   └── GET/POST/PUT/PATCH/DELETE /api/*
          └── api middleware (CORS, JSON error formatting)
              └── Resource Handler (Params, Query, Valid, Authenticated, Inject)
                  └── Service / Model ORM / Queue / Event
                      └── Json<T> / Created<T> / NoContent
```

<a name="application-boot-phases"></a>
## Application boot phases

Seluruh susunan aplikasi dideklarasikan di `src/app.rs` melalui `Application::configure()`. Saat `create()` atau `run()` dijalankan, Taoh mengeksekusi fase berikut secara deterministik:

1. **Environment & Config (`config`)**: Memuat `.env`, menjalankan hook `config()` dari setiap plugin/provider, lalu menerapkan file konfigurasi aplikasi di `src/config/`.
2. **Registration (`register`)**: Menjalankan `register(&mut Registrar)` dari framework, plugin (`.with_plugin(...)`), serta callback aplikasi (`.with_routing(...)`, `.with_middleware(...)`, `.with_services(...)`).
3. **Boot (`boot`)**: Menjalankan hook async `boot(&Container)` dari setiap plugin/provider, dilanjutkan callback `.booted(...)` milik aplikasi. Jika ada validasi atau koneksi yang gagal pada fase ini, aplikasi berhenti dengan error yang jelas.

<a name="service-container"></a>
## Service container

Taoh menyertakan Dependency Injection container asinkron melalui `Registrar` dan `Container`.

<a name="registering-services"></a>
### Registering services

Daftarkan layanan melalui `.with_services(...)` di `src/app.rs` atau di dalam `Plugin::register`:

```rust
use taoh::Application;

Application::configure()
    .with_services(|app| {
        app.instance(BillingConfig::default());

        app.singleton(|container| async move {
            let cfg = container.resolve::<BillingConfig>().await?;
            Ok(BillingClient::new(cfg))
        });
    })
```

- `instance(value)` — Menyimpan objek yang sudah jadi sebagai singleton.
- `singleton(factory)` — Membangun layanan secara lazy satu kali saat pertama kali di-resolve.
- `bind(factory)` — Membangun instance baru setiap kali di-resolve (transient).

<a name="resolving-services"></a>
### Resolving services

Suntikkan layanan langsung sebagai argumen handler, middleware, atau command dengan `Inject<T>`:

```rust
use taoh::container::Inject;
use taoh::plugin::PluginRegistry;
use taoh::prelude::*;

pub async fn summary(plugins: Inject<PluginRegistry>) -> Json<usize> {
    Json(plugins.len())
}
```

Di luar argumen handler (mis. dalam action function), panggil `taoh::resolve::<MyService>().await?`.

<a name="the-context"></a>
## The Context

Setiap request HTTP, eksekusi console command, background job, dan `#[taoh::test]` berjalan di dalam sebuah `Context` terisolasi yang menyediakan:

- Jam aplikasi (`taoh::now()`) yang dapat dibekukan atau dimajukan di test (`app.travel(...)`).
- Memoisasi per-request via `#[taoh::once]` atau `taoh::once(...)`.
- Akses ke konfigurasi (`taoh::config()`), container, dan pelaporan error (`taoh::report(...)`).

<a name="spa-bootstrap-and-redux-hydration"></a>
## SPA bootstrap and Redux hydration

Taoh menghindari layar kosong (loading flash) saat halaman pertama kali dibuka:

1. Handler `spa::show` membangun `AppBootstrap` (nama aplikasi, versi Taoh, environment, flash `status`, dan daftar `plugins` aktif dari `Inject<PluginRegistry>`).
2. `resources/views/app.html` menyerialisasinya ke `window.__APP_BOOTSTRAP__` menggunakan filter MiniJinja `|js` yang aman dari XSS.
3. `resources/js/store/slices/appSlice.ts` membaca `window.__APP_BOOTSTRAP__` sebagai `initialState` Redux sehingga komponen React langsung me-render data awal sejak frame pertama.
4. Untuk pembaruan dinamis selama sesi berlangsung, frontend memanggil `dispatch(fetchAppBootstrap())` ke `GET /api/bootstrap`.

<a name="next-steps"></a>
## Next steps

- [Routing, Handlers & Validation](routing.md)
- [Frontend: React, Redux, Tailwind & Vite Plus](frontend.md)
- [Plugin Development](plugins.md)
