use axum::{Router, routing::post};

use super::handler;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/pdf/merge", post(handler::merge_pdfs))
        .route("/pdf/split", post(handler::split_pdf))
}
