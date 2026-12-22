# Roles & Permissions (RBAC)

- [Introduction](#introduction)
- [Database schema and migrations](#database-schema-and-migrations)
- [Setting up a model with `HasRoles`](#setting-up-a-model)
- [Managing roles and permissions](#managing-roles-and-permissions)
    - [Working with roles](#working-with-roles)
    - [Working with direct permissions](#working-with-direct-permissions)
    - [Checking access and super-admin wildcard](#checking-access)
- [Protecting routes with RBAC middleware](#protecting-routes-with-rbac-middleware)
- [Built-in RBAC REST API](#built-in-rbac-rest-api)
- [Frontend Redux slice and `<Can>` component](#frontend-redux-slice-and-can-component)
- [CLI commands (`rbac:list` & `make:rbac`)](#cli-commands)
- [Testing RBAC](#testing-rbac)
- [Next steps](#next-steps)

<a name="introduction"></a>
## Introduction

Taoh menyertakan fitur **Role-Based Access Control (RBAC)** bawaan melalui modul `taoh::rbac`. Sistem ini memisahkan peran (**Role**, seperti `super-admin`, `admin`, `teacher`, `student`) dan izin granular (**Permission**, seperti `users.view`, `users.manage`, `roles.manage`) sehingga hak akses dapat diberikan lewat peran maupun langsung ke model pengguna.

<a name="database-schema-and-migrations"></a>
## Database schema and migrations

Starter kit sudah menyertakan migrasi RBAC di `database/migrations/0001_01_01_000004_create_rbac_tables.rs`:

```rust
taoh::rbac::tables!();
```

Macro ini membuat 5 tabel portabel yang bekerja identik di **PostgreSQL, MySQL/MariaDB, dan SQLite**:

| Tabel | Peran |
|---|---|
| `roles` | Daftar peran (`id`, `name`, `guard_name`, timestamps) |
| `permissions` | Daftar izin granular (`id`, `name`, `guard_name`, timestamps) |
| `role_has_permissions` | Relasi many-to-many antara `roles` dan `permissions` |
| `model_has_roles` | Relasi polymorphic antara model (mis. `User`) dan `roles` |
| `model_has_permissions` | Izin langsung (direct permission) ke model tertentu |

Jalankan migrasi & seeder bawaan (`super-admin`, `admin`, `user`):

```shell
taoh migrate
taoh db:seed
```

<a name="setting-up-a-model"></a>
## Setting up a model with `HasRoles`

Implementasikan trait `taoh::rbac::HasRoles` pada model `User` Anda (sudah terpasang di `src/models/user.rs`):

```rust
use taoh::rbac::HasRoles;

impl HasRoles for User {
    fn rbac_model_type() -> &'static str {
        "User"
    }

    fn rbac_model_id(&self) -> i64 {
        self.id as i64
    }
}
```

<a name="managing-roles-and-permissions"></a>
## Managing roles and permissions

<a name="working-with-roles"></a>
### Working with roles

```rust
use taoh::rbac::{HasRoles, Role};

let editor = Role::create_default("editor").await?;
editor.give_permissions(&["posts.view", "posts.edit"]).await?;

user.assign_role("editor").await?;
user.assign_roles(&["editor", "reviewer"]).await?;
user.remove_role("reviewer").await?;
user.sync_roles(&["editor"]).await?;
```

<a name="working-with-direct-permissions"></a>
### Working with direct permissions

```rust
user.give_permission("posts.publish").await?;
user.revoke_permission("posts.publish").await?;
user.sync_permissions(&["posts.publish", "posts.archive"]).await?;
```

<a name="checking-access"></a>
### Checking access and super-admin wildcard

```rust
let is_admin = user.has_role("admin").await?;
let any_role = user.has_any_role(&["admin", "editor"]).await?;
let can_edit = user.has_permission("posts.edit").await?;          // direct ATAU via role
let direct_only = user.has_direct_permission("posts.publish").await?;
let all_perms = user.all_permissions().await?;
```

> [!TIP]
> Berikan izin wildcard `taoh::rbac::WILDCARD_PERMISSION` (`"*"`) ke role `super-admin`. Setiap pemanggilan `has_permission`, `has_any_permission`, dan `has_all_permissions` otomatis mengembalikan `true` bagi pemilik izin `"*"`.

<a name="protecting-routes-with-rbac-middleware"></a>
## Protecting routes with RBAC middleware

Gunakan middleware bawaan di `src/http/middleware/rbac.rs` langsung pada route atau grup:

```rust
use crate::http::middleware::{
    require_any_role, require_permission, require_role, require_role_or_permission,
};

route.get("/admin/dashboard", admin::show).middleware(require_role("admin"));
route.get("/staff/reports", reports::index).middleware(require_any_role(&["admin", "staff"]));
route.post("/posts", posts::store).middleware(require_permission("posts.create"));
route.delete("/posts/{post}", posts::destroy).middleware(require_role_or_permission("admin", "posts.delete"));
```

Middleware mengembalikan **`401 Unauthorized`** bila pengguna belum login dan **`403 Forbidden`** bila peran/izin tidak terpenuhi.

<a name="built-in-rbac-rest-api"></a>
## Built-in RBAC REST API

Starter kit sudah menyediakan endpoint manajemen RBAC di `src/routes/web.rs` (dengan session auth & proteksi CSRF) (semuanya dilindungi `Authenticate` + permission):

| Method | URI | Permission | Fungsi |
|---|---|---|---|
| `GET` | `/api/rbac/me` | *(authenticated)* | Ambil `roles` & `permissions` milik user aktif |
| `GET` | `/api/rbac/roles` | `roles.view` | Daftar seluruh role beserta permission-nya |
| `POST` | `/api/rbac/roles` | `roles.manage` | Buat/update role dan sinkronkan permission-nya |
| `GET` | `/api/rbac/permissions` | `roles.view` | Daftar seluruh permission |
| `POST` | `/api/rbac/permissions` | `roles.manage` | Buat permission baru |
| `POST` | `/api/rbac/users/{user}/roles` | `users.assign_roles` | Sinkronkan daftar role milik user tertentu |

<a name="frontend-redux-slice-and-can-component"></a>
## Frontend Redux slice and `<Can>` component

State akses pengguna tersedia di Redux store melalui `resources/js/store/slices/rbacSlice.ts`:

```tsx
import { useEffect } from 'react';

import { Can } from '@/components/Can';
import { useAppDispatch } from '@/store/hooks';
import { fetchMyAccess } from '@/store/slices/rbacSlice';

export function Toolbar() {
    const dispatch = useAppDispatch();

    useEffect(() => {
        void dispatch(fetchMyAccess());
    }, [dispatch]);

    return (
        <div className="flex gap-2">
            <Can permission="roles.manage">
                <button type="button">Kelola Role</button>
            </Can>
            <Can anyRole={['super-admin', 'admin']}>
                <button type="button">Panel Admin</button>
            </Can>
        </div>
    );
}
```

<a name="cli-commands"></a>
## CLI commands (`rbac:list` & `make:rbac`)

```shell
taoh rbac:list          # Tampilkan tabel seluruh role dan permission di database
taoh rbac:list --json   # Output JSON untuk otomasi
taoh make:rbac          # Scaffold RBAC ke proyek Taoh lama yang belum memiliki RBAC
```

<a name="testing-rbac"></a>
## Testing RBAC

Lihat contoh lengkap pengujian RBAC di `tests/rbac.rs`:

```shell
taoh test rbac
```

<a name="next-steps"></a>
## Next steps

- [Authentication, Policies & Security](security.md)
- [Plugin Development](plugins.md)
- [Testing](testing.md)
