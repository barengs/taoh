pub mod rbac;
pub mod security;

use taoh::http::{Next, middleware};
use taoh::prelude::*;

pub use rbac::{require_any_role, require_permission, require_role, require_role_or_permission};
pub use security::security_headers;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
