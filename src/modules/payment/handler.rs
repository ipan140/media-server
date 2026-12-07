use axum::{Json, extract::State, http::StatusCode};

use super::dto::{CheckoutRequest, CheckoutResponse, MidtransWebhookPayload};
use crate::{error::AppResult, shared::middleware::AuthUser, state::AppState};

#[utoipa::path(
    post,
    path = "/api/v1/payments/midtrans/checkout",
    tag = "Payments",
    security(("bearer_auth" = [])),
    request_body = CheckoutRequest,
    responses((status = 200, description = "Midtrans Snap checkout created", body = CheckoutResponse))
)]
pub async fn checkout(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CheckoutRequest>,
) -> AppResult<Json<CheckoutResponse>> {
    let res = state
        .payment_service
        .create_checkout(&auth.user_id, payload)
        .await?;
    Ok(Json(res))
}

#[utoipa::path(
    post,
    path = "/api/v1/payments/midtrans/webhook",
    tag = "Payments",
    request_body = MidtransWebhookPayload,
    responses((status = 200, description = "Midtrans webhook processed"))
)]
pub async fn webhook(
    State(state): State<AppState>,
    Json(payload): Json<MidtransWebhookPayload>,
) -> AppResult<StatusCode> {
    state.payment_service.handle_webhook(payload).await?;
    Ok(StatusCode::OK)
}
