//! Role-Based Access Control (RBAC): roles, permissions, direct & inherited grants,
//! database migrations, and console inspection (`taoh rbac:list`).
//!
//! Add the migration macro to your application's `database/migrations/` directory:
//!
//! ```no_run
//! // database/migrations/0001_01_01_000004_create_rbac_tables.rs
//! taoh::rbac::tables!();
//! ```
//!
//! Then implement [`HasRoles`] on your `User` model to assign roles, grant permissions,
//! and check access via `user.has_role("admin")` or `user.has_permission("posts.edit")`.

use std::collections::BTreeSet;
use std::future::Future;

use serde::Serialize;

use crate::console::{Console, clap};
use crate::db::{self, Transaction, col, values};
use crate::error::Result;
use crate::foundation::Application;

/// The default guard name used when no explicit guard is provided.
pub const DEFAULT_GUARD: &str = "web";

/// A wildcard permission granting access to every permission check.
pub const WILDCARD_PERMISSION: &str = "*";

/// Define a migration's `migrate` function to create Taoh's 5 RBAC tables:
/// `roles`, `permissions`, `role_has_permissions`, `model_has_roles`, and `model_has_permissions`.
///
/// Put the macro alone in a migration file under `database/migrations/`:
///
/// ```no_run
/// // database/migrations/0001_01_01_000004_create_rbac_tables.rs
/// taoh::rbac::tables!();
/// ```
#[doc(hidden)]
#[macro_export]
macro_rules! __rbac_tables {
    () => {
        pub async fn migrate(tx: &mut ::taoh::db::Transaction<'_>) -> ::taoh::Result<()> {
            ::taoh::rbac::migrate(tx).await
        }
    };
}

pub use crate::__rbac_tables as tables;

/// Create the 5 portable RBAC tables (PostgreSQL, MySQL/MariaDB, and SQLite).
pub async fn migrate(tx: &mut Transaction<'_>) -> Result<()> {
    tx.schema()
        .create("roles", |table| {
            table.id();
            table.string("name").length(125);
            table.string("guard_name").length(64).default(DEFAULT_GUARD);
            table.timestamps();
            table.unique(["name", "guard_name"]);
        })
        .await?;

    tx.schema()
        .create("permissions", |table| {
            table.id();
            table.string("name").length(125);
            table.string("guard_name").length(64).default(DEFAULT_GUARD);
            table.timestamps();
            table.unique(["name", "guard_name"]);
        })
        .await?;

    tx.schema()
        .create("role_has_permissions", |table| {
            table.foreign_id("permission_id").constrained().cascade_on_delete();
            table.foreign_id("role_id").constrained().cascade_on_delete();
            table.primary(["permission_id", "role_id"]);
        })
        .await?;

    tx.schema()
        .create("model_has_roles", |table| {
            table.foreign_id("role_id").constrained().cascade_on_delete();
            table.string("model_type").length(125);
            table.big_integer("model_id");
            table.primary(["role_id", "model_type", "model_id"]);
            table.index(["model_type", "model_id"]);
        })
        .await?;

    tx.schema()
        .create("model_has_permissions", |table| {
            table.foreign_id("permission_id").constrained().cascade_on_delete();
            table.string("model_type").length(125);
            table.big_integer("model_id");
            table.primary(["permission_id", "model_type", "model_id"]);
            table.index(["model_type", "model_id"]);
        })
        .await?;

    Ok(())
}

/// A named role that groups zero or more [`Permission`] entries under a guard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, db::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Role {
    /// Primary key.
    pub id: i64,
    /// Unique role name within `guard_name` (e.g. `"super-admin"`, `"admin"`, `"teacher"`).
    pub name: String,
    /// Authentication guard scope (defaults to `"web"`).
    pub guard_name: String,
}

/// A named permission representing an allowed action (e.g. `"users.manage"`, `"roles.view"`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, db::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Permission {
    /// Primary key.
    pub id: i64,
    /// Unique permission name within `guard_name`.
    pub name: String,
    /// Authentication guard scope (defaults to `"web"`).
    pub guard_name: String,
}

/// A role paired with its assigned permission names, convenient for JSON APIs and CLI output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleWithPermissions {
    /// Role primary key.
    pub id: i64,
    /// Role name.
    pub name: String,
    /// Guard name.
    pub guard_name: String,
    /// Sorted list of permissions attached to this role.
    pub permissions: Vec<String>,
}

impl Role {
    /// Find an existing role by name and guard, or create it if it does not exist.
    pub async fn find_or_create(name: &str, guard_name: &str) -> Result<Self> {
        if let Some(existing) = Self::find_by_name(name, guard_name).await? {
            return Ok(existing);
        }

        let now = crate::now();
        let id = db::table("roles")
            .insert_get_id(
                values! {
                    name: name,
                    guard_name: guard_name,
                    created_at: &now,
                    updated_at: &now,
                },
                "id",
            )
            .await?;

        Ok(Self {
            id,
            name: name.to_owned(),
            guard_name: guard_name.to_owned(),
        })
    }

    /// Find or create a role under [`DEFAULT_GUARD`].
    pub async fn create_default(name: &str) -> Result<Self> {
        Self::find_or_create(name, DEFAULT_GUARD).await
    }

    /// Find a role by name and guard.
    pub async fn find_by_name(name: &str, guard_name: &str) -> Result<Option<Self>> {
        db::table("roles")
            .select(["id", "name", "guard_name"])
            .filter(col("name").eq(name) & col("guard_name").eq(guard_name))
            .first()
            .await
    }

    /// Return all roles ordered by name.
    pub async fn all() -> Result<Vec<Self>> {
        db::table("roles")
            .select(["id", "name", "guard_name"])
            .order_by("name")
            .get()
            .await
    }

    /// Delete a role by primary key. Returns `true` if a row was removed.
    pub async fn delete_by_id(id: i64) -> Result<bool> {
        let deleted = db::table("roles").filter(col("id").eq(id)).delete().await?;
        Ok(deleted > 0)
    }

    /// Return all roles along with their assigned permission names.
    pub async fn all_with_permissions() -> Result<Vec<RoleWithPermissions>> {
        let roles = Self::all().await?;
        let mut results = Vec::with_capacity(roles.len());
        for role in roles {
            let permissions = role.permission_names().await?;
            results.push(RoleWithPermissions {
                id: role.id,
                name: role.name,
                guard_name: role.guard_name,
                permissions,
            });
        }
        Ok(results)
    }

    /// Attach a permission (creating it if necessary) to this role.
    pub async fn give_permission(&self, permission: &str) -> Result<()> {
        let perm = Permission::find_or_create(permission, &self.guard_name).await?;
        db::table("role_has_permissions")
            .insert_or_ignore(values! {
                permission_id: perm.id,
                role_id: self.id,
            })
            .await?;
        Ok(())
    }

    /// Attach multiple permissions to this role.
    pub async fn give_permissions(&self, permissions: &[&str]) -> Result<()> {
        for permission in permissions {
            self.give_permission(permission).await?;
        }
        Ok(())
    }

    /// Detach a permission from this role.
    pub async fn revoke_permission(&self, permission: &str) -> Result<()> {
        if let Some(perm) = Permission::find_by_name(permission, &self.guard_name).await? {
            db::table("role_has_permissions")
                .filter(col("role_id").eq(self.id) & col("permission_id").eq(perm.id))
                .delete()
                .await?;
        }
        Ok(())
    }

    /// Replace all permissions on this role with the given list.
    pub async fn sync_permissions(&self, permissions: &[&str]) -> Result<()> {
        db::table("role_has_permissions")
            .filter(col("role_id").eq(self.id))
            .delete()
            .await?;
        self.give_permissions(permissions).await
    }

    /// Return all [`Permission`] records attached to this role.
    pub async fn permissions(&self) -> Result<Vec<Permission>> {
        db::table("permissions as p")
            .join("role_has_permissions as rhp", col("rhp.permission_id").eq(col("p.id")))
            .filter(col("rhp.role_id").eq(self.id))
            .select(["p.id", "p.name", "p.guard_name"])
            .order_by("p.name")
            .get()
            .await
    }

    /// Return sorted permission names attached to this role.
    pub async fn permission_names(&self) -> Result<Vec<String>> {
        let permissions = self.permissions().await?;
        Ok(permissions.into_iter().map(|perm| perm.name).collect())
    }

    /// Check whether this role grants `permission` (or [`WILDCARD_PERMISSION`]).
    pub async fn has_permission(&self, permission: &str) -> Result<bool> {
        let names = self.permission_names().await?;
        Ok(names.iter().any(|name| name == permission || name == WILDCARD_PERMISSION))
    }
}

impl Permission {
    /// Find an existing permission by name and guard, or create it if it does not exist.
    pub async fn find_or_create(name: &str, guard_name: &str) -> Result<Self> {
        if let Some(existing) = Self::find_by_name(name, guard_name).await? {
            return Ok(existing);
        }

        let now = crate::now();
        let id = db::table("permissions")
            .insert_get_id(
                values! {
                    name: name,
                    guard_name: guard_name,
                    created_at: &now,
                    updated_at: &now,
                },
                "id",
            )
            .await?;

        Ok(Self {
            id,
            name: name.to_owned(),
            guard_name: guard_name.to_owned(),
        })
    }

    /// Find or create a permission under [`DEFAULT_GUARD`].
    pub async fn create_default(name: &str) -> Result<Self> {
        Self::find_or_create(name, DEFAULT_GUARD).await
    }

    /// Find a permission by name and guard.
    pub async fn find_by_name(name: &str, guard_name: &str) -> Result<Option<Self>> {
        db::table("permissions")
            .select(["id", "name", "guard_name"])
            .filter(col("name").eq(name) & col("guard_name").eq(guard_name))
            .first()
            .await
    }

    /// Return all permissions ordered by name.
    pub async fn all() -> Result<Vec<Self>> {
        db::table("permissions")
            .select(["id", "name", "guard_name"])
            .order_by("name")
            .get()
            .await
    }
}

/// Role & permission management methods for any model (typically `User`).
pub trait HasRoles: Sync {
    /// Stable model type label stored in `model_has_roles.model_type` (for example, `"User"`).
    fn rbac_model_type() -> &'static str;

    /// Primary key value stored in `model_has_roles.model_id`.
    fn rbac_model_id(&self) -> i64;

    /// Guard scope used by this model (defaults to `"web"`).
    fn rbac_guard_name() -> &'static str {
        DEFAULT_GUARD
    }

    /// Assign a role to this model (creating the role if it does not yet exist).
    fn assign_role(&self, role: &str) -> impl Future<Output = Result<()>> + Send {
        let model_type = Self::rbac_model_type();
        let model_id = self.rbac_model_id();
        let guard = Self::rbac_guard_name();
        let role = role.to_owned();
        async move {
            let role = Role::find_or_create(&role, guard).await?;
            db::table("model_has_roles")
                .insert_or_ignore(values! {
                    role_id: role.id,
                    model_type: model_type,
                    model_id: model_id,
                })
                .await?;
            Ok(())
        }
    }

    /// Assign multiple roles to this model.
    fn assign_roles<'a>(&'a self, roles: &'a [&'a str]) -> impl Future<Output = Result<()>> + Send + 'a {
        async move {
            for role in roles {
                self.assign_role(role).await?;
            }
            Ok(())
        }
    }

    /// Remove a role from this model.
    fn remove_role(&self, role: &str) -> impl Future<Output = Result<()>> + Send {
        let model_type = Self::rbac_model_type();
        let model_id = self.rbac_model_id();
        let guard = Self::rbac_guard_name();
        let role = role.to_owned();
        async move {
            if let Some(role) = Role::find_by_name(&role, guard).await? {
                db::table("model_has_roles")
                    .filter(
                        col("role_id").eq(role.id)
                            & col("model_type").eq(model_type)
                            & col("model_id").eq(model_id),
                    )
                    .delete()
                    .await?;
            }
            Ok(())
        }
    }

    /// Replace all roles on this model with the given list.
    fn sync_roles<'a>(&'a self, roles: &'a [&'a str]) -> impl Future<Output = Result<()>> + Send + 'a {
        let model_type = Self::rbac_model_type();
        let model_id = self.rbac_model_id();
        async move {
            db::table("model_has_roles")
                .filter(col("model_type").eq(model_type) & col("model_id").eq(model_id))
                .delete()
                .await?;
            self.assign_roles(roles).await
        }
    }

    /// Return all [`Role`] records assigned to this model.
    fn roles(&self) -> impl Future<Output = Result<Vec<Role>>> + Send {
        let model_type = Self::rbac_model_type();
        let model_id = self.rbac_model_id();
        let guard = Self::rbac_guard_name();
        async move {
            db::table("roles as r")
                .join("model_has_roles as mhr", col("mhr.role_id").eq(col("r.id")))
                .filter(
                    col("mhr.model_type").eq(model_type)
                        & col("mhr.model_id").eq(model_id)
                        & col("r.guard_name").eq(guard),
                )
                .select(["r.id", "r.name", "r.guard_name"])
                .order_by("r.name")
                .get()
                .await
        }
    }

    /// Return sorted role names assigned to this model.
    fn role_names(&self) -> impl Future<Output = Result<Vec<String>>> + Send {
        async move {
            let roles = self.roles().await?;
            Ok(roles.into_iter().map(|role| role.name).collect())
        }
    }

    /// Check whether this model has the given role.
    fn has_role(&self, role: &str) -> impl Future<Output = Result<bool>> + Send {
        let role = role.to_owned();
        async move {
            let roles = self.role_names().await?;
            Ok(roles.iter().any(|name| name == &role))
        }
    }

    /// Check whether this model has at least one of the given roles.
    fn has_any_role<'a>(&'a self, roles: &'a [&'a str]) -> impl Future<Output = Result<bool>> + Send + 'a {
        async move {
            let assigned = self.role_names().await?;
            Ok(roles.iter().any(|wanted| assigned.iter().any(|name| name == wanted)))
        }
    }

    /// Check whether this model has every role in the given list.
    fn has_all_roles<'a>(&'a self, roles: &'a [&'a str]) -> impl Future<Output = Result<bool>> + Send + 'a {
        async move {
            let assigned = self.role_names().await?;
            Ok(roles.iter().all(|wanted| assigned.iter().any(|name| name == wanted)))
        }
    }

    /// Grant a direct permission to this model (creating the permission if it does not yet exist).
    fn give_permission(&self, permission: &str) -> impl Future<Output = Result<()>> + Send {
        let model_type = Self::rbac_model_type();
        let model_id = self.rbac_model_id();
        let guard = Self::rbac_guard_name();
        let permission = permission.to_owned();
        async move {
            let perm = Permission::find_or_create(&permission, guard).await?;
            db::table("model_has_permissions")
                .insert_or_ignore(values! {
                    permission_id: perm.id,
                    model_type: model_type,
                    model_id: model_id,
                })
                .await?;
            Ok(())
        }
    }

    /// Grant multiple direct permissions to this model.
    fn give_permissions<'a>(&'a self, permissions: &'a [&'a str]) -> impl Future<Output = Result<()>> + Send + 'a {
        async move {
            for permission in permissions {
                self.give_permission(permission).await?;
            }
            Ok(())
        }
    }

    /// Revoke a direct permission from this model.
    fn revoke_permission(&self, permission: &str) -> impl Future<Output = Result<()>> + Send {
        let model_type = Self::rbac_model_type();
        let model_id = self.rbac_model_id();
        let guard = Self::rbac_guard_name();
        let permission = permission.to_owned();
        async move {
            if let Some(perm) = Permission::find_by_name(&permission, guard).await? {
                db::table("model_has_permissions")
                    .filter(
                        col("permission_id").eq(perm.id)
                            & col("model_type").eq(model_type)
                            & col("model_id").eq(model_id),
                    )
                    .delete()
                    .await?;
            }
            Ok(())
        }
    }

    /// Replace all direct permissions on this model with the given list.
    fn sync_permissions<'a>(&'a self, permissions: &'a [&'a str]) -> impl Future<Output = Result<()>> + Send + 'a {
        let model_type = Self::rbac_model_type();
        let model_id = self.rbac_model_id();
        async move {
            db::table("model_has_permissions")
                .filter(col("model_type").eq(model_type) & col("model_id").eq(model_id))
                .delete()
                .await?;
            self.give_permissions(permissions).await
        }
    }

    /// Return sorted direct permission names granted directly to this model.
    fn direct_permissions(&self) -> impl Future<Output = Result<Vec<String>>> + Send {
        let model_type = Self::rbac_model_type();
        let model_id = self.rbac_model_id();
        let guard = Self::rbac_guard_name();
        async move {
            let rows: Vec<Permission> = db::table("permissions as p")
                .join("model_has_permissions as mhp", col("mhp.permission_id").eq(col("p.id")))
                .filter(
                    col("mhp.model_type").eq(model_type)
                        & col("mhp.model_id").eq(model_id)
                        & col("p.guard_name").eq(guard),
                )
                .select(["p.id", "p.name", "p.guard_name"])
                .order_by("p.name")
                .get()
                .await?;
            Ok(rows.into_iter().map(|perm| perm.name).collect())
        }
    }

    /// Return sorted permission names inherited through this model's assigned roles.
    fn permissions_via_roles(&self) -> impl Future<Output = Result<Vec<String>>> + Send {
        let model_type = Self::rbac_model_type();
        let model_id = self.rbac_model_id();
        let guard = Self::rbac_guard_name();
        async move {
            let rows: Vec<Permission> = db::table("permissions as p")
                .join("role_has_permissions as rhp", col("rhp.permission_id").eq(col("p.id")))
                .join("model_has_roles as mhr", col("mhr.role_id").eq(col("rhp.role_id")))
                .filter(
                    col("mhr.model_type").eq(model_type)
                        & col("mhr.model_id").eq(model_id)
                        & col("p.guard_name").eq(guard),
                )
                .select(["p.id", "p.name", "p.guard_name"])
                .order_by("p.name")
                .get()
                .await?;
            let unique: BTreeSet<String> = rows.into_iter().map(|perm| perm.name).collect();
            Ok(unique.into_iter().collect())
        }
    }

    /// Return sorted deduplicated union of direct permissions and permissions inherited from roles.
    fn all_permissions(&self) -> impl Future<Output = Result<Vec<String>>> + Send {
        async move {
            let mut set = BTreeSet::new();
            for perm in self.direct_permissions().await? {
                set.insert(perm);
            }
            for perm in self.permissions_via_roles().await? {
                set.insert(perm);
            }
            Ok(set.into_iter().collect())
        }
    }

    /// Check whether this model directly holds `permission`.
    fn has_direct_permission(&self, permission: &str) -> impl Future<Output = Result<bool>> + Send {
        let permission = permission.to_owned();
        async move {
            let direct = self.direct_permissions().await?;
            Ok(direct.iter().any(|name| name == &permission || name == WILDCARD_PERMISSION))
        }
    }

    /// Check whether this model holds `permission` directly or via any assigned role
    /// (also returning `true` when granted [`WILDCARD_PERMISSION`] `"*"`).
    fn has_permission(&self, permission: &str) -> impl Future<Output = Result<bool>> + Send {
        let permission = permission.to_owned();
        async move {
            let all = self.all_permissions().await?;
            Ok(all.iter().any(|name| name == &permission || name == WILDCARD_PERMISSION))
        }
    }

    /// Check whether this model holds at least one of the given permissions.
    fn has_any_permission<'a>(
        &'a self,
        permissions: &'a [&'a str],
    ) -> impl Future<Output = Result<bool>> + Send + 'a {
        async move {
            let all = self.all_permissions().await?;
            if all.iter().any(|name| name == WILDCARD_PERMISSION) {
                return Ok(true);
            }
            Ok(permissions.iter().any(|wanted| all.iter().any(|name| name == wanted)))
        }
    }

    /// Check whether this model holds every permission in the given list.
    fn has_all_permissions<'a>(
        &'a self,
        permissions: &'a [&'a str],
    ) -> impl Future<Output = Result<bool>> + Send + 'a {
        async move {
            let all = self.all_permissions().await?;
            if all.iter().any(|name| name == WILDCARD_PERMISSION) {
                return Ok(true);
            }
            Ok(permissions.iter().all(|wanted| all.iter().any(|name| name == wanted)))
        }
    }
}

/// List all RBAC roles and permissions in the database.
#[derive(clap::Parser)]
#[command(name = "rbac:list")]
pub(crate) struct RbacList {
    /// Print roles and permissions as JSON.
    #[arg(long)]
    json: bool,
}

#[crate::console::command]
impl RbacList {
    async fn handle(self, _app: &Application, console: &mut Console) -> Result<()> {
        let roles = Role::all_with_permissions().await?;
        let permissions = Permission::all().await?;

        if self.json {
            let payload = serde_json::json!({
                "roles": roles,
                "permissions": permissions,
            });
            console.line(serde_json::to_string_pretty(&payload)?);
            return Ok(());
        }

        if roles.is_empty() && permissions.is_empty() {
            console.info("No RBAC roles or permissions found.");
            return Ok(());
        }

        if !roles.is_empty() {
            let headers = ["Role", "Guard", "Permissions"];
            let rows: Vec<[String; 3]> = roles
                .into_iter()
                .map(|role| {
                    let perms = if role.permissions.is_empty() {
                        "-".to_owned()
                    } else {
                        role.permissions.join(", ")
                    };
                    [role.name, role.guard_name, perms]
                })
                .collect();
            console.table(headers, rows);
        }

        Ok(())
    }
}
