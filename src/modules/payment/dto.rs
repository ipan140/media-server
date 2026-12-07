use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct CheckoutRequest {
    pub plan: String, // "pro"
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CheckoutResponse {
    pub order_id: String,
    pub snap_token: String,
    pub redirect_url: String,
    pub amount_idr: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MidtransWebhookPayload {
    pub order_id: String,
    pub transaction_status: String,
}
