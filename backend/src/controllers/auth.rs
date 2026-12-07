use axum::{Json, extract::State, routing::{get, patch, post}};
use axum_extra::extract::CookieJar;
use loco_rs::{app::AppContext, controller::Routes};
use serde::{Deserialize, Serialize};

use crate::{
    error::ApiError,
    services::auth::{
        AuthUser, RegisterPrivateInput, RegistrationStatusDto, SESSION_COOKIE_NAME,
        UpdateProfileInput, UserProfile, authenticate_user, build_clear_session_cookie,
        build_session_cookie, get_registration_status, register_private_user, revoke_session,
        update_user_profile,
    },
};

#[derive(Debug, Deserialize)]
pub struct LoginPayload {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub user: UserProfile,
}

#[derive(Debug, Serialize)]
pub struct MessageResponse {
    pub ok: bool,
    pub message: String,
}

async fn login(
    State(ctx): State<AppContext>,
    jar: CookieJar,
    Json(payload): Json<LoginPayload>,
) -> Result<(CookieJar, Json<AuthResponse>), ApiError> {
    if payload.email.trim().is_empty() || payload.password.is_empty() {
        return Err(ApiError::bad_request(
            "Email dan kata sandi wajib diisi.",
        ));
    }

    let Some((user, token)) = authenticate_user(&ctx.db, &payload.email, &payload.password).await?
    else {
        return Err(ApiError::unauthorized(
            "Email atau kata sandi tidak cocok.",
        ));
    };

    let jar = jar.add(build_session_cookie(token));
    Ok((jar, Json(AuthResponse { user })))
}

async fn logout(
    State(ctx): State<AppContext>,
    jar: CookieJar,
) -> Result<(CookieJar, Json<MessageResponse>), ApiError> {
    if let Some(cookie) = jar.get(SESSION_COOKIE_NAME) {
        let _ = revoke_session(&ctx.db, cookie.value()).await;
    }
    let jar = jar.add(build_clear_session_cookie());
    Ok((
        jar,
        Json(MessageResponse {
            ok: true,
            message: "Berhasil keluar dari sesi.".to_string(),
        }),
    ))
}

async fn registration_status(
    State(ctx): State<AppContext>,
) -> Result<Json<RegistrationStatusDto>, ApiError> {
    Ok(Json(get_registration_status(&ctx.db).await?))
}

async fn register(
    State(ctx): State<AppContext>,
    jar: CookieJar,
    Json(payload): Json<RegisterPrivateInput>,
) -> Result<(CookieJar, Json<AuthResponse>), ApiError> {
    let (user, token) = register_private_user(&ctx.db, payload).await?;
    let jar = jar.add(build_session_cookie(token));
    Ok((jar, Json(AuthResponse { user })))
}

async fn me(AuthUser(user): AuthUser) -> Json<AuthResponse> {
    Json(AuthResponse { user })
}

async fn update_profile(
    State(ctx): State<AppContext>,
    AuthUser(user): AuthUser,
    Json(payload): Json<UpdateProfileInput>,
) -> Result<Json<AuthResponse>, ApiError> {
    let updated = update_user_profile(&ctx.db, &user.id, payload).await?;
    Ok(Json(AuthResponse { user: updated }))
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("api/auth")
        .add("/login", post(login))
        .add("/register", post(register))
        .add("/registration-status", get(registration_status))
        .add("/logout", post(logout))
        .add("/me", get(me))
        .add("/profile", patch(update_profile))
}
