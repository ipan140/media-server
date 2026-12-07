use axum::{
    Json,
    body::Body,
    extract::{Path, State},
    http::{StatusCode, header},
    response::Response,
};
use tokio::fs::File;
use tokio_util::io::ReaderStream;

use super::dto::{RegisterTrackRequest, TrackDto};
use crate::{
    error::{AppError, AppResult},
    shared::middleware::AuthUser,
    state::AppState,
};

#[utoipa::path(
    post,
    path = "/api/v1/audio/tracks",
    tag = "Audio",
    security(("bearer_auth" = [])),
    request_body = RegisterTrackRequest,
    responses((status = 200, description = "Track registered", body = TrackDto))
)]
pub async fn register_track(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<RegisterTrackRequest>,
) -> AppResult<Json<TrackDto>> {
    let track = state
        .audio_service
        .register_track(&auth.user_id, &payload.file_id)
        .await?;
    Ok(Json(track))
}

#[utoipa::path(
    get,
    path = "/api/v1/audio/tracks",
    tag = "Audio",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "List tracks", body = [TrackDto]))
)]
pub async fn list_tracks(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<TrackDto>>> {
    let tracks = state.audio_service.list_tracks(&auth.user_id).await?;
    Ok(Json(tracks))
}

#[utoipa::path(
    get,
    path = "/api/v1/audio/tracks/{id}/stream",
    tag = "Audio",
    security(("bearer_auth" = [])),
    params(("id" = String, Path, description = "Track ID")),
    responses((status = 200, description = "Stream audio track"))
)]
pub async fn stream_track(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(track_id): Path<String>,
) -> AppResult<Response> {
    let (path, mime) = state
        .audio_service
        .get_track_file_path(&auth.user_id, &track_id)
        .await?;
    let file = File::open(path).await?;
    let stream = ReaderStream::new(file);
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .body(Body::from_stream(stream))
        .map_err(|e| AppError::Internal(e.to_string()))
}
