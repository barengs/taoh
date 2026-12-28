use serde::Serialize;
use serde_json::json;
use taoh::auth::Authenticated;
use taoh::http::Created;
use taoh::prelude::*;
use taoh::rbac::{DEFAULT_GUARD, HasRoles, Permission, Role, RoleWithPermissions};
use taoh::routing::Params;

use crate::models::User;
use crate::plugins::{AuditEntry, AuditLogPlugin};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserAccess {
    pub user_id: u64,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserWithRoles {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub roles: Vec<String>,
}

#[taoh::input]
#[validate(authenticated)]
pub struct SaveRole {
    #[validate(required, max_length(125))]
    pub name: String,
    #[serde(default)]
    pub permissions: Vec<String>,
}

#[taoh::input]
#[validate(authenticated)]
pub struct SavePermission {
    #[validate(required, max_length(125))]
    pub name: String,
}

#[taoh::input]
#[validate(authenticated)]
pub struct SyncUserRoles {
    #[serde(default)]
    pub roles: Vec<String>,
}

pub async fn me(Authenticated(user): Authenticated<User>) -> taoh::Result<Json<UserAccess>> {
    let roles = user.role_names().await?;
    let permissions = user.all_permissions().await?;

    Ok(Json(UserAccess {
        user_id: user.id,
        roles,
        permissions,
    }))
}

pub async fn roles_index() -> taoh::Result<Json<Vec<RoleWithPermissions>>> {
    let roles = Role::all_with_permissions().await?;

    Ok(Json(roles))
}

pub async fn roles_store(Valid(input): Valid<SaveRole>) -> taoh::Result<Created<RoleWithPermissions>> {
    let role = Role::find_or_create(&input.name, DEFAULT_GUARD).await?;
    let perms: Vec<&str> = input.permissions.iter().map(String::as_str).collect();
    role.sync_permissions(&perms).await?;
    let permissions = role.permission_names().await?;

    Ok(Created(RoleWithPermissions {
        id: role.id,
        name: role.name,
        guard_name: role.guard_name,
        permissions,
    }))
}

pub async fn permissions_index() -> taoh::Result<Json<Vec<Permission>>> {
    let permissions = Permission::all().await?;

    Ok(Json(permissions))
}

pub async fn permissions_store(Valid(input): Valid<SavePermission>) -> taoh::Result<Created<Permission>> {
    let permission = Permission::find_or_create(&input.name, DEFAULT_GUARD).await?;

    Ok(Created(permission))
}

pub async fn sync_user_roles(
    Authenticated(actor): Authenticated<User>,
    target: User,
    Valid(input): Valid<SyncUserRoles>,
) -> taoh::Result<Json<UserAccess>> {
    let previous_roles = target.role_names().await?;
    let names: Vec<&str> = input.roles.iter().map(String::as_str).collect();
    target.sync_roles(&names).await?;

    let roles = target.role_names().await?;
    let permissions = target.all_permissions().await?;

    let _ = AuditLogPlugin::log(
        AuditEntry::new("rbac.user_roles_synced")
            .event("updated")
            .actor(actor.id, Some(actor.email))
            .subject("User", Some(target.id.to_string()))
            .diff(&json!({ "roles": previous_roles }), &json!({ "roles": &roles })),
    )
    .await;

    Ok(Json(UserAccess {
        user_id: target.id,
        roles,
        permissions,
    }))
}

pub async fn users_index() -> taoh::Result<Json<Vec<UserWithRoles>>> {
    let users = User::query().order_by(User::id).limit(100).get().await?;
    let mut rows = Vec::with_capacity(users.len());
    for user in users {
        let roles = user.role_names().await?;
        rows.push(UserWithRoles {
            id: user.id,
            name: user.name,
            email: user.email,
            roles,
        });
    }

    Ok(Json(rows))
}

pub async fn roles_destroy(Params(id): Params<i64>) -> taoh::Result<Response> {
    if !Role::delete_by_id(id).await? {
        return Ok(StatusCode::NOT_FOUND.into_response());
    }
    Ok(StatusCode::NO_CONTENT.into_response())
}
