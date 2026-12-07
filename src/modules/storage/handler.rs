use axum::{
    Json,
    body::Body,
    extract::{Multipart, Path, Query, State},
    http::{StatusCode, header},
    response::Response,
};
use tokio::fs::File;
use tokio_util::io::ReaderStream;

use super::dto::{FileDto, ShareRequest, ShareResponse};
use crate::{
    error::{AppError, AppResult},
    shared::{middleware::AuthUser, pagination::{PaginatedResponse, PaginationParams}},
    state::AppState,
};

#[utoipa::path(
    post,
    path = "/api/v1/storage/upload",
    tag = "Storage",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "File uploaded", body = FileDto))
)]
pub async fn upload(
    auth: AuthUser,
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> AppResult<Json<FileDto>> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(e.to_string()))?
    {
        if field.name() == Some("file") {
            let filename = field
                .file_name()
                .map(|s| s.to_string())
                .unwrap_or_else(|| "upload.bin".to_string());
            let mime = field
                .content_type()
                .map(|s| s.to_string())
                .unwrap_or_else(|| {
                    mime_guess::from_path(&filename)
                        .first_or_octet_stream()
                        .to_string()
                });
            let data = field
                .bytes()
                .await
                .map_err(|e| AppError::BadRequest(e.to_string()))?;

            let file = state
                .storage_service
                .upload_file(&auth.user_id, &filename, &mime, &data)
                .await?;
            return Ok(Json(file));
        }
    }

    Err(AppError::BadRequest("Missing 'file' field in multipart".into()))
}

#[utoipa::path(
    get,
    path = "/api/v1/storage/files",
    tag = "Storage",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "List user files"))
)]
pub async fn list_files(
    auth: AuthUser,
    State(state): State<AppState>,
    Query(params): Query<PaginationParams>,
) -> AppResult<Json<PaginatedResponse<FileDto>>> {
    let res = state.storage_service.list_files(&auth.user_id, params).await?;
    Ok(Json(res))
}

#[utoipa::path(
    get,
    path = "/api/v1/storage/files/{id}/download",
    tag = "Storage",
    security(("bearer_auth" = [])),
    params(("id" = String, Path, description = "File ID")),
    responses((status = 200, description = "Download file"))
)]
pub async fn download(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Response> {
    let file_meta = state.storage_service.get_user_file(&auth.user_id, &id).await?;
    stream_file_response(&file_meta).await
}

#[utoipa::path(
    post,
    path = "/api/v1/storage/files/{id}/share",
    tag = "Storage",
    security(("bearer_auth" = [])),
    params(("id" = String, Path, description = "File ID")),
    request_body = ShareRequest,
    responses((status = 200, description = "Share link created", body = ShareResponse))
)]
pub async fn create_share(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<ShareRequest>,
) -> AppResult<Json<ShareResponse>> {
    let res = state
        .storage_service
        .create_share_link(&auth.user_id, &id, payload)
        .await?;
    Ok(Json(res))
}

#[utoipa::path(
    get,
    path = "/api/v1/storage/shared/{token}",
    tag = "Storage",
    params(("token" = String, Path, description = "Share token")),
    responses((status = 200, description = "Download shared file"))
)]
pub async fn download_shared(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> AppResult<Response> {
    let file_meta = state.storage_service.get_shared_file(&token).await?;
    stream_file_response(&file_meta).await
}

#[utoipa::path(
    delete,
    path = "/api/v1/storage/files/{id}",
    tag = "Storage",
    security(("bearer_auth" = [])),
    params(("id" = String, Path, description = "File ID")),
    responses((status = 204, description = "File deleted"))
)]
pub async fn delete_file(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<StatusCode> {
    state.storage_service.delete_file(&auth.user_id, &id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn stream_file_response(file_meta: &FileDto) -> AppResult<Response> {
    let file = File::open(&file_meta.stored_path).await?;
    let stream = ReaderStream::new(file);
    let body = Body::from_stream(stream);

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, &file_meta.mime_type)
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{}\"", file_meta.original_name),
        )
        .body(body)
        .map_err(|e| AppError::Internal(e.to_string()))
}
