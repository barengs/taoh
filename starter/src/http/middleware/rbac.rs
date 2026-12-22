use taoh::auth::Auth;
use taoh::http::{Next, middleware};
use taoh::prelude::*;
use taoh::rbac::HasRoles;

use crate::models::User;

/// Require the authenticated user to have a specific role (returns `401` if guest, `403` if missing).
#[middleware]
pub async fn require_role(
    auth: Auth<User>,
    request: Request,
    next: Next,
    role: &'static str,
) -> taoh::Result<Response> {
    let user = auth.user().await?.or_abort(401)?;
    taoh::abort_unless(user.has_role(role).await?, 403)?;

    Ok(next.run(request).await)
}

/// Require the authenticated user to hold at least one of the listed roles.
#[middleware]
pub async fn require_any_role(
    auth: Auth<User>,
    request: Request,
    next: Next,
    roles: &'static [&'static str],
) -> taoh::Result<Response> {
    let user = auth.user().await?.or_abort(401)?;
    taoh::abort_unless(user.has_any_role(roles).await?, 403)?;

    Ok(next.run(request).await)
}

/// Require the authenticated user to have a specific permission (direct or inherited via role).
#[middleware]
pub async fn require_permission(
    auth: Auth<User>,
    request: Request,
    next: Next,
    permission: &'static str,
) -> taoh::Result<Response> {
    let user = auth.user().await?.or_abort(401)?;
    taoh::abort_unless(user.has_permission(permission).await?, 403)?;

    Ok(next.run(request).await)
}

/// Require the authenticated user to have either the given role OR the given permission.
#[middleware]
pub async fn require_role_or_permission(
    auth: Auth<User>,
    request: Request,
    next: Next,
    role: &'static str,
    permission: &'static str,
) -> taoh::Result<Response> {
    let user = auth.user().await?.or_abort(401)?;
    let allowed = user.has_role(role).await? || user.has_permission(permission).await?;
    taoh::abort_unless(allowed, 403)?;

    Ok(next.run(request).await)
}
