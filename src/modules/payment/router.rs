use axum::{Router, routing::post};

use super::handler;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/midtrans/checkout", post(handler::checkout))
        .route("/midtrans/webhook", post(handler::webhook))
}
