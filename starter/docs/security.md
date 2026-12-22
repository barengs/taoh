# Authentication, Policies & Security

- [Authentication](#authentication)
    - [Session authentication](#session-authentication)
    - [Protecting routes](#protecting-routes)
- [Authorization policies](#authorization-policies)
- [Hashing and encryption](#hashing-and-encryption)
- [CSRF protection](#csrf-protection)
- [Hiding sensitive model fields](#hiding-sensitive-model-fields)
- [Next steps](#next-steps)

<a name="authentication"></a>
## Authentication

<a name="session-authentication"></a>
### Session authentication

Model `User` di `src/models/user.rs` menurunkan `#[derive(Authenticatable)]` dan didaftarkan pada `src/app.rs`:

```rust
.with_auth(|auth, _| {
    auth.session::<model::Users<User>>();
})
```

Login dan logout pada handler API:

```rust
use taoh::auth::Auth;
use taoh::http::NoContent;
use taoh::prelude::*;

use crate::models::User;

#[taoh::input]
pub struct LoginInput {
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: String,
}

pub async fn login(request: Request, Valid(input): Valid<LoginInput>) -> taoh::Result<Json<User>> {
    let user = Auth::attempt(&request, &input.email, &input.password)
        .await?
        .or_abort(401)?;

    Ok(Json(user))
}

pub async fn logout(request: Request) -> taoh::Result<NoContent> {
    Auth::logout(&request).await?;
    Ok(NoContent)
}
```

<a name="protecting-routes"></a>
### Protecting routes

Gunakan middleware `Authenticate` pada route/grup atau extractor `Authenticated(user): Authenticated<User>` pada handler:

```rust
use taoh::auth::Authenticate;

route.middleware(Authenticate).group(|route| {
    route.get("/me", auth::me);
});
```

<a name="authorization-policies"></a>
## Authorization policies

Autentikasi hanya memastikan **siapa** pengguna, sedangkan otorisasi menentukan **apa** yang boleh dilakukan. Definisikan policy di file model terkait:

```rust
use taoh::auth::policy;

use crate::models::{Course, User};

#[policy]
pub struct CoursePolicy;

impl CoursePolicy {
    pub fn update(user: &User, course: &Course) -> bool {
        course.teacher_id == user.id
    }

    pub fn delete(user: &User, course: &Course) -> bool {
        course.teacher_id == user.id
    }
}
```

Terapkan langsung pada struct input validasi:

```rust
#[taoh::input(fills = Course)]
#[validate(authorize(CoursePolicy::update, route))]
pub struct UpdateCourse {
    #[validate(required, max_length(150))]
    pub title: String,
}
```

<a name="hashing-and-encryption"></a>
## Hashing and encryption

- **Password**: Kolom bertipe `taoh::hash::PasswordHash` otomatis di-hash menggunakan bcrypt (`BCRYPT_ROUNDS=12` di produksi, `4` di testing). Verifikasi manual tersedia lewat `taoh::hash::check`.
- **Encryption**: `taoh::crypt::encrypt_string` dan `decrypt_string` memakai `APP_KEY` (AES-256-CBC). Saat merotasi kunci, pindahkan kunci lama ke `APP_PREVIOUS_KEYS` (dipisahkan koma) agar data lama tetap bisa didekripsi.

<a name="csrf-protection"></a>
## CSRF protection

Grup middleware `web` otomatis menyetel cookie `XSRF-TOKEN`. Client HTTP di `resources/js/services/api.ts` sudah otomatis membaca cookie `XSRF-TOKEN` dan melampirkannya sebagai header `X-XSRF-TOKEN` pada setiap request `POST`, `PUT`, `PATCH`, dan `DELETE`.

<a name="hiding-sensitive-model-fields"></a>
## Hiding sensitive model fields

Selalu tandai kolom sensitif dengan `#[serde(skip)]` agar tidak pernah bocor dalam respons JSON:

```rust
#[serde(skip)]
pub password: PasswordHash,
#[serde(skip)]
pub remember_token: Option<RememberToken>,
```

<a name="next-steps"></a>
## Next steps

- [Frontend: React, Redux, Tailwind & Vite Plus](frontend.md)
- [Testing](testing.md)
