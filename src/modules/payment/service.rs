use reqwest::Client;
use serde_json::json;
use std::sync::Arc;
use uuid::Uuid;

use super::{
    dto::{CheckoutRequest, CheckoutResponse, MidtransWebhookPayload},
    repository::PaymentRepository,
};
use crate::{
    error::{AppError, AppResult},
    modules::auth::{dto::UpgradePlanRequest, service::AuthService},
};

pub struct PaymentService {
    repo: PaymentRepository,
    auth_service: Arc<AuthService>,
    server_key: String,
    is_production: bool,
    http: Client,
}

impl PaymentService {
    pub fn new(
        repo: PaymentRepository,
        auth_service: Arc<AuthService>,
        server_key: String,
        is_production: bool,
    ) -> Self {
        Self {
            repo,
            auth_service,
            server_key,
            is_production,
            http: Client::new(),
        }
    }

    pub async fn create_checkout(
        &self,
        user_id: &str,
        req: CheckoutRequest,
    ) -> AppResult<CheckoutResponse> {
        let amount_idr = match req.plan.as_str() {
            "pro" => 50_000_i64,
            _ => return Err(AppError::BadRequest("Invalid plan. Use 'pro'".into())),
        };

        let order_id = format!("MEDIA-{}", Uuid::new_v4());
        let snap_url = if self.is_production {
            "https://app.midtrans.com/snap/v1/transactions"
        } else {
            "https://app.sandbox.midtrans.com/snap/v1/transactions"
        };

        let body = json!({
            "transaction_details": {
                "order_id": order_id,
                "gross_amount": amount_idr
            }
        });

        let res = self
            .http
            .post(snap_url)
            .basic_auth(&self.server_key, Some(""))
            .json(&body)
            .send()
            .await
            .map_err(|e| AppError::Internal(format!("Midtrans request failed: {}", e)))?;

        if !res.status().is_success() {
            let err_text = res.text().await.unwrap_or_default();
            return Err(AppError::BadRequest(format!(
                "Midtrans error: {}",
                err_text
            )));
        }

        let json_res: serde_json::Value = res
            .json()
            .await
            .map_err(|e| AppError::Internal(format!("Midtrans parse error: {}", e)))?;

        let snap_token = json_res["token"].as_str().unwrap_or_default().to_string();
        let redirect_url = json_res["redirect_url"]
            .as_str()
            .unwrap_or_default()
            .to_string();

        self.repo
            .create_transaction(
                &order_id,
                user_id,
                &req.plan,
                amount_idr,
                &snap_token,
                &redirect_url,
            )
            .await?;

        Ok(CheckoutResponse {
            order_id,
            snap_token,
            redirect_url,
            amount_idr,
        })
    }

    pub async fn handle_webhook(&self, payload: MidtransWebhookPayload) -> AppResult<()> {
        let is_paid = matches!(
            payload.transaction_status.as_str(),
            "settlement" | "capture"
        );

        if let Some((user_id, plan)) = self
            .repo
            .update_status(&payload.order_id, &payload.transaction_status)
            .await?
        {
            if is_paid {
                self.auth_service
                    .upgrade_plan(&user_id, UpgradePlanRequest { plan })
                    .await?;
            }
        }
        Ok(())
    }
}
