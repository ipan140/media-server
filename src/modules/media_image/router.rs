use axum::{
    Router,
    routing::{get, post},
};

use super::handler;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/albums", post(handler::create_album).get(handler::list_albums))
        .route("/albums/{album_id}/photos", get(handler::list_album_photos))
        .route("/photos", post(handler::add_photo))
        .route("/files/{file_id}/resize", post(handler::resize_image))
}
