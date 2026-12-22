# Routing, Handlers & Validation

- [Basic routing](#basic-routing)
    - [The default route files](#the-default-route-files)
    - [Resource routes](#resource-routes)
    - [Route groups and middleware](#route-groups-and-middleware)
    - [Fallback routes](#fallback-routes)
- [Writing handlers and extractors](#writing-handlers-and-extractors)
    - [Argument ordering rule](#argument-ordering-rule)
- [Request validation](#request-validation)
    - [Body input (`#[taoh::input]`)](#body-input)
    - [Partial updates with `Sometimes<T>`](#partial-updates)
    - [Query parameters (`#[taoh::query]`)](#query-parameters)
- [Responses](#responses)
- [Error handling](#error-handling)
- [CORS](#cors)
- [Next steps](#next-steps)

<a name="basic-routing"></a>
## Basic routing

Setiap route memasangkan metode HTTP dan pola URI dengan handler `async`:

```rust
use taoh::prelude::*;

pub fn routes(route: &mut Router) {
    route.get("/health-detail", async || "ok");
}
```

<a name="the-default-route-files"></a>
### The default route files

Route didaftarkan di `src/app.rs` dari tiga file di `src/routes/`:

- `src/routes/web.rs` — Menjalankan middleware group `web` (session, encrypted cookies, CSRF) dan melayani SPA shell.
- `src/routes/api.rs` — Otomatis mendapat prefix `/api`, menjalankan middleware `api` (CORS, JSON error), dan otomatis menjawab `/api/*` yang tidak cocok dengan JSON `404`.
- `src/routes/channels.rs` — Otorisasi private/presence channel untuk broadcasting.

<a name="resource-routes"></a>
### Resource routes

Gunakan macro `resource!` untuk mendaftarkan endpoint CRUD sekaligus dari sebuah modul handler:

```rust
use taoh::prelude::*;
use taoh::routing::{Action, resource};

use crate::http::handlers::students;

pub fn routes(route: &mut Router) {
    resource!(students).except([Action::Create, Action::Edit]);
}
```

| Method | URI (di `api.rs`) | Handler |
|---|---|---|
| `GET` | `/api/students` | `students::index` |
| `POST` | `/api/students` | `students::store` |
| `GET` | `/api/students/{student}` | `students::show` |
| `PUT`, `PATCH` | `/api/students/{student}` | `students::update` |
| `DELETE` | `/api/students/{student}` | `students::destroy` |

<a name="route-groups-and-middleware"></a>
### Route groups and middleware

Kelompokkan route yang berbagi prefix atau middleware:

```rust
use taoh::auth::Authenticate;

route.prefix("/admin").middleware(Authenticate).group(|route| {
    route.get("/stats", admin::stats::show);
});
```

Tulis middleware kustom di `src/http/middleware/` dengan atribut `#[middleware]`:

```rust
use taoh::http::{Next, middleware};
use taoh::prelude::*;

#[middleware]
pub async fn trace_timing(request: Request, next: Next) -> Response {
    let started = std::time::Instant::now();
    let response = next.run(request).await;

    response.with_header("x-response-ms", started.elapsed().as_millis().to_string())
}
```

<a name="fallback-routes"></a>
### Fallback routes

Di `src/routes/web.rs`, `route.fallback(spa::show)` melayani shell React untuk rute SPA ketika pengguna me-refresh halaman secara langsung (misalnya `/students/42`). Request non-`GET`/`HEAD` ke URL tak dikenal tetap menerima `404` tanpa menjalankan fallback.

<a name="writing-handlers-and-extractors"></a>
## Writing handlers and extractors

Handler menerima data melalui extractor bertipe:

| Extractor | Kegunaan |
|---|---|
| `Params(id): Params<u64>` | Parameter path (otomatis `404` jika tipe tidak cocok) |
| `student: Student` | Route Model Binding (query otomatis dari DB, `404` jika tidak ada) |
| `Query(q): Query<SearchQuery>` | Query string tervalidasi |
| `Valid(input): Valid<NewStudent>` | Payload JSON/form tervalidasi |
| `Authenticated(user): Authenticated<User>` | User terautentikasi (`401` di API bila guest) |
| `Inject(svc): Inject<MyService>` | Layanan dari DI container |
| `request: Request` | Akses penuh ke request HTTP & session |

<a name="argument-ordering-rule"></a>
### Argument ordering rule

> [!IMPORTANT]
> Extractor yang mengonsumsi body atau request penuh (`Valid<T>`, `ValidRequest<T>`, `Json<T>`, atau `Request`) **harus selalu diletakkan sebagai argumen terakhir** pada fungsi handler.

```rust
// Benar: Inject sebelum Request / Valid
pub async fn show(registry: Inject<PluginRegistry>, request: Request) -> Json<AppBootstrap> {
    Json(AppBootstrap::from_request(&request, &registry))
}
```

<a name="request-validation"></a>
## Request validation

<a name="body-input"></a>
### Body input (`#[taoh::input]`)

```rust
use taoh::http::Created;
use taoh::model::create;
use taoh::prelude::*;

use crate::models::Student;

#[taoh::input(fills = Student)]
#[validate(authenticated)]
pub struct NewStudent {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, email, unique("students", "email"))]
    pub email: String,
}

pub async fn store(Valid(input): Valid<NewStudent>) -> taoh::Result<Created<Student>> {
    let student = create!(Student { ..input }).await?;

    Ok(Created(student))
}
```

Jika validasi gagal pada endpoint API, Taoh otomatis merespons `422 Unprocessable Content`:

```json
{
    "message": "The email field must be a valid email address.",
    "errors": {
        "email": ["The email field must be a valid email address."]
    }
}
```

<a name="partial-updates"></a>
### Partial updates with `Sometimes<T>`

```rust
use taoh::validation::Sometimes;

#[taoh::input]
pub struct PatchStudent {
    #[validate(max_length(120))]
    pub name: Sometimes<String>,
    pub notes: Sometimes<Option<String>>,
}
```

<a name="query-parameters"></a>
### Query parameters (`#[taoh::query]`)

```rust
#[taoh::query]
pub struct StudentQuery {
    #[default]
    pub search: String,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}
```

<a name="responses"></a>
## Responses

- `Json(data)` — `200 OK` dengan `application/json`.
- `Created(data)` — `201 Created` dengan `application/json`.
- `NoContent` — `204 No Content`.
- `view("app", data! { ... })` — Render template MiniJinja HTML.
- `File::download(path)` / `Download::new(filename, bytes)` — Unduhan file.
- `Streamed::channel(...)` / `EventStream::channel(...)` — Streaming & Server-Sent Events (SSE).

<a name="error-handling"></a>
## Error handling

Hentikan request seketika dengan `abort!` atau `abort_if`:

```rust
taoh::abort!(404, "Data tidak ditemukan.");
taoh::abort_if(!can_edit, 403)?;
```

Definisikan error domain bertipe dengan `#[derive(thiserror::Error, taoh::errors::Status)]`:

```rust
use taoh::errors::Status;

#[derive(Debug, thiserror::Error, Status)]
pub enum ClassError {
    #[error("Kuota kelas sudah penuh.")]
    #[status(409)]
    QuotaExceeded,
}
```

Untuk menambahkan error validasi secara manual di dalam handler:

```rust
use taoh::validation::invalid;

invalid!(email => "Email ini sudah terdaftar.");
```

<a name="cors"></a>
## CORS

Sesuaikan origin, method, header, dan `credentials` pada `src/config/cors.rs`. Secara default seluruh path `api/*` sudah dikonfigurasi agar siap melayani client frontend maupun aplikasi eksternal.

<a name="next-steps"></a>
## Next steps

- [Database, Migrations & ORM Models](database.md)
- [Security](security.md)
- [Testing](testing.md)
