use axum::{
    Router,
    routing::{delete, get, post},
};

use super::handler;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/upload", post(handler::upload))
        .route("/files", get(handler::list_files))
        .route("/files/{id}/download", get(handler::download))
        .route("/files/{id}/share", post(handler::create_share))
        .route("/files/{id}", delete(handler::delete_file))
        .route("/shared/{token}", get(handler::download_shared))
}
