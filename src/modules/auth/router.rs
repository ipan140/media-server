use axum::{
    Router,
    routing::{get, post},
};

use super::handler;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/register", post(handler::register))
        .route("/login", post(handler::login))
        .route("/upgrade", post(handler::upgrade_plan))
        .route("/plan", get(handler::get_plan))
}
