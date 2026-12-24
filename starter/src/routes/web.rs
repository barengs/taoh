use taoh::auth::Authenticate;
use taoh::prelude::*;

use crate::http::handlers::{auth, monitor, rbac, spa, uploads};
use crate::http::middleware::require_permission;

pub fn routes(route: &mut Router) {
    route.get("/", spa::show);

    route.prefix("/api/auth").group(|route| {
        route.get("/me", auth::me);
        route.post("/register", auth::register);
        route.post("/login", auth::login);
        route.post("/logout", auth::logout);
        route.middleware(Authenticate).group(|route| {
            route.patch("/profile", auth::update_profile);
            route.put("/password", auth::update_password);
            route.get("/tokens", auth::tokens_index);
            route.post("/tokens", auth::tokens_store);
            route.delete("/tokens/{id}", auth::tokens_destroy);
        });
    });

    route.prefix("/api/rbac").middleware(Authenticate).group(|route| {
        route.get("/me", rbac::me);
        route
            .get("/users", rbac::users_index)
            .middleware(require_permission("roles.view"));
        route
            .get("/roles", rbac::roles_index)
            .middleware(require_permission("roles.view"));
        route
            .post("/roles", rbac::roles_store)
            .middleware(require_permission("roles.manage"));
        route
            .delete("/roles/{id}", rbac::roles_destroy)
            .middleware(require_permission("roles.manage"));
        route
            .get("/permissions", rbac::permissions_index)
            .middleware(require_permission("roles.view"));
        route
            .post("/permissions", rbac::permissions_store)
            .middleware(require_permission("roles.manage"));
        route
            .post("/users/{user}/roles", rbac::sync_user_roles)
            .middleware(require_permission("users.assign_roles"));
    });

    route.prefix("/api/uploads").middleware(Authenticate).group(|route| {
        route.get("/", uploads::index);
        route.post("/", uploads::store);
        route.delete("/{name}", uploads::destroy);
    });

    route.prefix("/api/realtime").middleware(Authenticate).group(|route| {
        route.get("/snapshot", monitor::realtime_snapshot);
    });

    route.prefix("/api/admin/monitor").middleware(Authenticate).group(|route| {
        route
            .get("/", monitor::show)
            .middleware(require_permission("roles.view"));
        route
            .delete("/failed/{id}", monitor::destroy_failed_job)
            .middleware(require_permission("roles.manage"));
    });

    route.fallback(spa::show);
}
