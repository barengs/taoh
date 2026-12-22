# Testing

- [Introduction](#introduction)
- [Writing HTTP feature tests](#writing-http-feature-tests)
    - [Testing JSON APIs](#testing-json-apis)
    - [Testing authenticated routes](#testing-authenticated-routes)
    - [Testing the SPA shell view](#testing-the-spa-shell-view)
- [Database isolation](#database-isolation)
- [Faking subsystems](#faking-subsystems)
- [Testing jobs and time-dependent logic](#testing-jobs-and-time-dependent-logic)
- [Running tests](#running-tests)
- [Next steps](#next-steps)

<a name="introduction"></a>
## Introduction

Taoh menyediakan harness pengujian HTTP in-process melalui atribut `#[taoh::test]`. Setiap test mengirim request nyata melewati seluruh pipeline middleware, routing, validasi, handler, dan database tanpa perlu membuka port jaringan.

<a name="writing-http-feature-tests"></a>
## Writing HTTP feature tests

Letakkan test integrasi di direktori `tests/`:

<a name="testing-json-apis"></a>
### Testing JSON APIs

```rust
use taoh::testing::prelude::*;

#[taoh::test]
async fn the_api_reports_taoh_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "taoh": taoh::VERSION }));
}
```

<a name="testing-authenticated-routes"></a>
### Testing authenticated routes

```rust
use app::models::User;
use taoh::testing::prelude::*;

#[taoh::test]
async fn authenticated_users_can_view_their_profile(app: Application) -> taoh::Result<()> {
    let user = User::factory().create().await?;

    app.get("/api/me")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("email", &user.email);

    Ok(())
}
```

<a name="testing-the-spa-shell-view"></a>
### Testing the SPA shell view

```rust
use taoh::testing::prelude::*;

#[taoh::test]
async fn the_spa_shell_renders_at_root(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_view_is("app")
        .assert_view_has("bootstrap.taohVersion", taoh::VERSION)
        .assert_see("window.__APP_BOOTSTRAP__");
}
```

<a name="database-isolation"></a>
## Database isolation

Konfigurasi di `src/testing.rs` mengaktifkan `.refresh_database()` sehingga setiap test berjalan dalam transaksi database terisolasi yang otomatis di-rollback saat selesai.

> [!NOTE]
> Karena rollback transaksi tidak mereset sequence auto-increment PostgreSQL, selalu bandingkan ID berdasarkan `model.id` yang dikembalikan factory, bukan angka hardcoded seperti `1`.

<a name="faking-subsystems"></a>
## Faking subsystems

Bind guard fake ke variabel bernama (jangan pakai `let _ = ...` karena akan langsung di-drop):

```rust
use taoh::{event, mail, queue};

let queue = queue::fake();
let mail = mail::fake();
let events = event::fake();
```

<a name="testing-jobs-and-time-dependent-logic"></a>
## Testing jobs and time-dependent logic

Uji job langsung dengan `app.job(...)` dan kontrol waktu tanpa `sleep`:

```rust
app.freeze_time();
app.travel(24.hours());
```

<a name="running-tests"></a>
## Running tests

```shell
taoh test                         # Jalankan seluruh test suite
taoh test system_info_plugin      # Filter test berdasarkan nama
```

<a name="next-steps"></a>
## Next steps

- [Deployment](deployment.md)
- [Plugin Development](plugins.md)
