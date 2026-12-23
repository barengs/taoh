use serde::Serialize;
use taoh::auth::Auth;
use taoh::hash::Password;
use taoh::http::Created;
use taoh::model::create;
use taoh::prelude::*;
use taoh::rate_limit::Limit;
use taoh::rbac::HasRoles;

use crate::models::User;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthUser {
    pub id: u64,
    pub name: String,
    pub email: String,
}

impl From<&User> for AuthUser {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthSessionPayload {
    pub user: Option<AuthUser>,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
}

#[taoh::input]
#[validate(anyone)]
pub struct RegisterInput {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, email, max_length(255), unique(User::email))]
    pub email: String,
    #[validate(required, min_length(8), confirmed)]
    pub password: Password,
}

#[taoh::input]
#[validate(anyone)]
pub struct LoginInput {
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

async fn session_payload(user: Option<User>) -> taoh::Result<AuthSessionPayload> {
    let Some(user) = user else {
        return Ok(AuthSessionPayload {
            user: None,
            roles: Vec::new(),
            permissions: Vec::new(),
        });
    };

    let roles = user.role_names().await?;
    let permissions = user.all_permissions().await?;

    Ok(AuthSessionPayload {
        user: Some(AuthUser::from(&user)),
        roles,
        permissions,
    })
}

pub async fn me(auth: Auth<User>) -> taoh::Result<Json<AuthSessionPayload>> {
    let user = auth.user().await?;

    Ok(Json(session_payload(user).await?))
}

pub async fn register(
    auth: Auth<User>,
    Valid(input): Valid<RegisterInput>,
) -> taoh::Result<Created<AuthSessionPayload>> {
    let user = create!(User {
        name: input.name,
        email: input.email.to_ascii_lowercase(),
        password: input.password,
    })
    .await?;

    auth.login(&user).await?;

    Ok(Created(session_payload(Some(user)).await?))
}

pub async fn login(
    auth: Auth<User>,
    Valid(input): Valid<LoginInput>,
) -> taoh::Result<Json<AuthSessionPayload>> {
    let user = auth
        .attempt(&input.email.to_ascii_lowercase(), &input.password)
        .remember(input.remember)
        .throttle(Limit::per_minute(5))
        .await?;

    Ok(Json(session_payload(Some(user)).await?))
}

pub async fn logout(auth: Auth<User>) -> taoh::Result<Json<AuthSessionPayload>> {
    auth.logout().await?;

    Ok(Json(session_payload(None).await?))
}
