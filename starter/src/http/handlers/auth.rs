use serde::Serialize;
use taoh::auth::{Auth, Authenticated};
use taoh::hash::Password;
use taoh::http::Created;
use taoh::model::{create, update};
use taoh::prelude::*;
use taoh::rate_limit::Limit;
use taoh::rbac::HasRoles;
use taoh::routing::Params;

use crate::models::{IssuedToken, PersonalAccessToken, TokenSummary, User};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthUser {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified: bool,
}

impl From<&User> for AuthUser {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
            email_verified: user.email_verified_at.is_some(),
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

#[taoh::input]
#[validate(authenticated)]
pub struct UpdateProfileInput {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, email, max_length(255))]
    pub email: String,
}

#[taoh::input]
#[validate(authenticated)]
pub struct ChangePasswordInput {
    #[validate(required)]
    pub current_password: Password,
    #[validate(required, min_length(8), confirmed)]
    pub password: Password,
}

#[taoh::input]
#[validate(authenticated)]
pub struct CreateTokenInput {
    #[validate(required, max_length(100))]
    pub name: String,
    #[serde(default)]
    pub abilities: Vec<String>,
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

fn validation_error_response(field: &str, message: &str) -> Response {
    (
        StatusCode::UNPROCESSABLE_ENTITY,
        Json(serde_json::json!({
            "message": message,
            "errors": { field: [message] }
        })),
    )
        .into_response()
}

pub async fn update_profile(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<UpdateProfileInput>,
) -> taoh::Result<Response> {
    let normalized_email = input.email.to_ascii_lowercase();
    if normalized_email != user.email {
        let taken = User::query()
            .filter(User::email.eq(&normalized_email))
            .filter(User::id.ne(user.id))
            .first()
            .await?;
        if taken.is_some() {
            return Ok(validation_error_response("email", "The email has already been taken."));
        }
    }

    update!(user {
        name: input.name,
        email: normalized_email,
    })
    .await?;

    Ok(Json(session_payload(Some(user)).await?).into_response())
}

pub async fn update_password(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<ChangePasswordInput>,
) -> taoh::Result<Response> {
    if !taoh::hash::check(&input.current_password, &user.password).await {
        return Ok(validation_error_response(
            "current_password",
            "The current password is incorrect.",
        ));
    }

    update!(user {
        password: input.password,
    })
    .await?;

    Ok(Json(serde_json::json!({ "updated": true })).into_response())
}

pub async fn tokens_index(Authenticated(user): Authenticated<User>) -> taoh::Result<Json<Vec<TokenSummary>>> {
    let tokens = PersonalAccessToken::query()
        .filter(PersonalAccessToken::user_id.eq(user.id))
        .order_by(PersonalAccessToken::id)
        .get()
        .await?;

    Ok(Json(tokens.iter().map(TokenSummary::from).collect()))
}

pub async fn tokens_store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<CreateTokenInput>,
) -> taoh::Result<Created<IssuedToken>> {
    let issued = PersonalAccessToken::issue(user.id, &input.name, &input.abilities).await?;

    Ok(Created(issued))
}

pub async fn tokens_destroy(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
) -> taoh::Result<Response> {
    let Some(token) = PersonalAccessToken::query()
        .filter(PersonalAccessToken::id.eq(id))
        .filter(PersonalAccessToken::user_id.eq(user.id))
        .first()
        .await?
    else {
        return Ok(StatusCode::NOT_FOUND.into_response());
    };

    token.delete().await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}
