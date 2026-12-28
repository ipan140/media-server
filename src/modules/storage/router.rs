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
        .route("/trash", get(handler::list_trash))
        .route("/trash/{id}/restore", post(handler::restore_file))
        .route("/trash/{id}", delete(handler::permanent_delete_file))
        .route("/quota", get(handler::get_quota))
        .route("/chunks/init", post(handler::init_chunk_upload))
        .route("/chunks/{upload_id}/{chunk_index}", post(handler::upload_chunk))
        .route("/chunks/{upload_id}/complete", post(handler::complete_chunk_upload))
        .route("/logs", get(handler::list_activity_logs))
        .route("/folders", post(handler::create_folder).get(handler::list_folders))
        .route("/folders/{id}", delete(handler::delete_folder))
        .route("/files/{id}/move", post(handler::move_file))
}
