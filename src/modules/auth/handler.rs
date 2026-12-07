use axum::{Json, extract::State};

use super::dto::{AuthResponse, LoginRequest, PlanResponse, RegisterRequest, UpgradePlanRequest};
use crate::{error::AppResult, shared::middleware::AuthUser, state::AppState};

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

#[utoipa::path(
    post,
    path = "/api/v1/auth/upgrade",
    tag = "Auth",
    security(("bearer_auth" = [])),
    request_body = UpgradePlanRequest,
    responses((status = 200, description = "Plan upgraded", body = PlanResponse))
)]
pub async fn upgrade_plan(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<UpgradePlanRequest>,
) -> AppResult<Json<PlanResponse>> {
    let res = state
        .auth_service
        .upgrade_plan(&auth.user_id, payload)
        .await?;
    Ok(Json(res))
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/plan",
    tag = "Auth",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Get current plan", body = PlanResponse))
)]
pub async fn get_plan(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<PlanResponse>> {
    let res = state.auth_service.get_plan(&auth.user_id).await?;
    Ok(Json(res))
}
