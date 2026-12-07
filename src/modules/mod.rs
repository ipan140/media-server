pub mod auth;
pub mod document;
pub mod media_audio;
pub mod media_image;
pub mod payment;
pub mod storage;

use axum::Router;

use crate::state::AppState;

pub fn api_routes() -> Router<AppState> {
    Router::new()
        .nest("/auth", auth::router::routes())
        .nest("/storage", storage::router::routes())
        .nest("/images", media_image::router::routes())
        .nest("/audio", media_audio::router::routes())
        .nest("/documents", document::router::routes())
        .nest("/payments", payment::router::routes())
}
