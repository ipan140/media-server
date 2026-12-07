use axum::{
    Router,
    routing::{get, post},
};

use super::handler;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/tracks", post(handler::register_track).get(handler::list_tracks))
        .route("/tracks/{id}/stream", get(handler::stream_track))
}
