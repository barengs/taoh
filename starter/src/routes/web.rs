use taoh::auth::Authenticate;
use taoh::prelude::*;

use crate::http::handlers::{auth, rbac, spa};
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

    route.fallback(spa::show);
}
