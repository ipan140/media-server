use axum::{
    Json,
    extract::{Path, State},
};

use super::dto::{
    AddPhotoRequest, AlbumDto, CreateAlbumRequest, PhotoDto, ResizeImageRequest,
    ResizeImageResponse,
};
use crate::{error::AppResult, shared::middleware::AuthUser, state::AppState};

#[utoipa::path(
    post,
    path = "/api/v1/images/albums",
    tag = "Images",
    security(("bearer_auth" = [])),
    request_body = CreateAlbumRequest,
    responses((status = 200, description = "Album created", body = AlbumDto))
)]
pub async fn create_album(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateAlbumRequest>,
) -> AppResult<Json<AlbumDto>> {
    let album = state
        .image_service
        .create_album(&auth.user_id, payload)
        .await?;
    Ok(Json(album))
}

#[utoipa::path(
    get,
    path = "/api/v1/images/albums",
    tag = "Images",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "List albums", body = [AlbumDto]))
)]
pub async fn list_albums(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<AlbumDto>>> {
    let albums = state.image_service.list_albums(&auth.user_id).await?;
    Ok(Json(albums))
}

#[utoipa::path(
    post,
    path = "/api/v1/images/photos",
    tag = "Images",
    security(("bearer_auth" = [])),
    request_body = AddPhotoRequest,
    responses((status = 200, description = "Photo added", body = PhotoDto))
)]
pub async fn add_photo(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<AddPhotoRequest>,
) -> AppResult<Json<PhotoDto>> {
    let photo = state.image_service.add_photo(&auth.user_id, payload).await?;
    Ok(Json(photo))
}

#[utoipa::path(
    get,
    path = "/api/v1/images/albums/{album_id}/photos",
    tag = "Images",
    security(("bearer_auth" = [])),
    params(("album_id" = String, Path, description = "Album ID")),
    responses((status = 200, description = "List album photos", body = [PhotoDto]))
)]
pub async fn list_album_photos(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(album_id): Path<String>,
) -> AppResult<Json<Vec<PhotoDto>>> {
    let photos = state.image_service.list_album_photos(&album_id).await?;
    Ok(Json(photos))
}

#[utoipa::path(
    post,
    path = "/api/v1/images/files/{file_id}/resize",
    tag = "Images",
    security(("bearer_auth" = [])),
    params(("file_id" = String, Path, description = "File ID")),
    request_body = ResizeImageRequest,
    responses((status = 200, description = "Image resized", body = ResizeImageResponse))
)]
pub async fn resize_image(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(file_id): Path<String>,
    Json(payload): Json<ResizeImageRequest>,
) -> AppResult<Json<ResizeImageResponse>> {
    let res = state
        .image_service
        .resize_image(&auth.user_id, &file_id, payload)
        .await?;
    Ok(Json(res))
}
