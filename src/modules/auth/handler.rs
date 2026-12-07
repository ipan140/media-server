use axum::{Json, extract::State};

use super::dto::{AuthResponse, LoginRequest, RegisterRequest};
use crate::{error::AppResult, state::AppState};

#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    tag = "Auth",
    request_body = RegisterRequest,
    responses((status = 200, description = "User registered", body = AuthResponse))
)]
pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> AppResult<Json<AuthResponse>> {
    let res = state.auth_service.register(payload).await?;
    Ok(Json(res))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    tag = "Auth",
    request_body = LoginRequest,
    responses((status = 200, description = "User logged in", body = AuthResponse))
)]
pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> AppResult<Json<AuthResponse>> {
    let res = state.auth_service.login(payload).await?;
    Ok(Json(res))
}
