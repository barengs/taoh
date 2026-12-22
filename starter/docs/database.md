# Database, Migrations & ORM Models

- [Configuration](#configuration)
- [Migrations](#migrations)
    - [Writing a migration](#writing-a-migration)
    - [Running migrations](#running-migrations)
- [Models](#models)
    - [Defining a model](#defining-a-model)
    - [Relationships](#relationships)
    - [Querying records](#querying-records)
    - [Creating, updating, and deleting](#creating-updating-and-deleting)
    - [Pagination](#pagination)
- [Factories and seeding](#factories-and-seeding)
- [Redis](#redis)
- [Next steps](#next-steps)

<a name="configuration"></a>
## Configuration

Konfigurasi database diatur di `.env` dan `src/config/database.rs`. Driver yang didukung dipilih melalui Cargo feature pada crate `taoh` di `Cargo.toml`:

- `database-postgres` *(default — `taoh new my-app` atau `--db postgres`)*
- `database-mysql` *(MySQL / MariaDB — `taoh new my-app --db mysql`)*
- `database-sqlite` *(SQLite — `taoh new my-app --db sqlite`)*

<a name="migrations"></a>
## Migrations

Migrasi disimpan di `database/migrations/` dan dimuat secara compile-time oleh `taoh::db::migrations!(fn migrations = "database/migrations");` di `src/app.rs`.

<a name="writing-a-migration"></a>
### Writing a migration

```rust
// database/migrations/2026_02_01_000000_create_courses_table.rs
use taoh::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> taoh::Result<()> {
    tx.schema()
        .create("courses", |table| {
            table.id();
            table.foreign_id("teacher_id").constrained("users").cascade_on_delete();
            table.string("code").unique();
            table.string("title");
            table.text("description").nullable();
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await
}
```

<a name="running-migrations"></a>
### Running migrations

```shell
taoh migrate          # Jalankan migrasi yang belum dieksekusi
taoh migrate:status   # Lihat status setiap file migrasi
taoh migrate:fresh    # Reset database & jalankan ulang semua migrasi (development)
```

<a name="models"></a>
## Models

<a name="defining-a-model"></a>
### Defining a model

Letakkan model, policy otorisasi, dan factory dalam satu file domain (mis. `src/models/course.rs`):

```rust
use taoh::model::{Faker, IntoCreate, create, factory, model};
use taoh::time::Timestamp;

use crate::models::User;

#[model]
pub struct Course {
    pub id: u64,
    #[belongs_to(User)]
    pub teacher_id: u64,
    pub code: String,
    pub title: String,
    pub description: Option<String>,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
```

<a name="relationships"></a>
### Relationships

Gunakan atribut `#[belongs_to(Parent)]` untuk mendefinisikan foreign key, lalu eager-load relasi saat mengambil daftar agar terhindar dari masalah query N+1.

<a name="querying-records"></a>
### Querying records

```rust
let courses = Course::query()
    .filter(Course::is_active.eq(true))
    .latest(Course::created_at)
    .limit(25)
    .get()
    .await?;

let course = Course::find_or_fail(id).await?;
```

<a name="creating-updating-and-deleting"></a>
### Creating, updating, and deleting

```rust
use taoh::model::{create, update};

let mut course = create!(Course {
    teacher_id: user.id,
    code: "ALG-101",
    title: "Algoritma Dasar",
    is_active: true,
})
.await?;

update!(course { title: "Algoritma & Struktur Data" }).await?;

course.delete().await?;
```

<a name="pagination"></a>
### Pagination

Selalu pasangkan pagination dengan pengurutan deterministik (`latest(...)` atau `order_by` + tie-breaker `id`):

```rust
let page = Course::query()
    .latest(Course::created_at)
    .order_by_desc(Course::id)
    .paginate(20)
    .await?;
```

<a name="factories-and-seeding"></a>
## Factories and seeding

Definisikan factory tepat di file model yang sama:

```rust
#[factory(Course)]
pub struct CourseFactory;

impl CourseFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Course> {
        create!(Course {
            teacher_id: User::factory(),
            code: fake.unique().bothify("CRS-####"),
            title: fake.sentence(3..6),
            is_active: true,
        })
    }
}
```

Tambahkan seeder di `database/seeders/mod.rs` lalu jalankan:

```shell
taoh db:seed
```

<a name="redis"></a>
## Redis

Dengan fitur `redis` aktif di `Cargo.toml`, Anda dapat menggunakan Redis untuk cache (`CACHE_STORE=redis`), session (`SESSION_DRIVER=redis`), queue (`QUEUE_CONNECTION=redis`), maupun pub/sub langsung lewat `taoh::redis`.

<a name="next-steps"></a>
## Next steps

- [Authentication, Policies & Security](security.md)
- [Testing](testing.md)
