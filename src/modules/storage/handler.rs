use axum::{
    Json,
    body::{Body, Bytes},
    extract::{Multipart, Path, Query, State},
    http::{StatusCode, header},
    response::Response,
};
use tokio::fs::File;
use tokio_util::io::ReaderStream;

use super::dto::{
    ActivityLogDto, ChunkUploadDto, CreateFolderRequest, FileDto, FileSearchQuery, FolderDto,
    InitChunkUploadRequest, MoveFileRequest, QuotaDto, ShareRequest, ShareResponse,
};
use crate::{
    error::{AppError, AppResult},
    shared::{middleware::AuthUser, pagination::PaginatedResponse},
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
    params(
        ("q" = Option<String>, Query, description = "Search by filename"),
        ("mime_type" = Option<String>, Query, description = "Filter by mime prefix (e.g. image, audio, application/pdf)"),
        ("tag" = Option<String>, Query, description = "Filter by photo tag")
    ),
    responses((status = 200, description = "List and search user files"))
)]
pub async fn list_files(
    auth: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<FileSearchQuery>,
) -> AppResult<Json<PaginatedResponse<FileDto>>> {
    let res = state
        .storage_service
        .search_files(&auth.user_id, query)
        .await?;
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
    responses((status = 204, description = "File moved to trash"))
)]
pub async fn delete_file(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<StatusCode> {
    state
        .storage_service
        .soft_delete_file(&auth.user_id, &id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/storage/trash",
    tag = "Trash",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "List trashed files", body = [FileDto]))
)]
pub async fn list_trash(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<FileDto>>> {
    let items = state.storage_service.list_trash(&auth.user_id).await?;
    Ok(Json(items))
}

#[utoipa::path(
    post,
    path = "/api/v1/storage/trash/{id}/restore",
    tag = "Trash",
    security(("bearer_auth" = [])),
    params(("id" = String, Path, description = "File ID")),
    responses((status = 200, description = "File restored from trash"))
)]
pub async fn restore_file(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<StatusCode> {
    state
        .storage_service
        .restore_file(&auth.user_id, &id)
        .await?;
    Ok(StatusCode::OK)
}

#[utoipa::path(
    delete,
    path = "/api/v1/storage/trash/{id}",
    tag = "Trash",
    security(("bearer_auth" = [])),
    params(("id" = String, Path, description = "File ID")),
    responses((status = 204, description = "File permanently deleted"))
)]
pub async fn permanent_delete_file(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<StatusCode> {
    state
        .storage_service
        .permanent_delete_file(&auth.user_id, &id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/storage/quota",
    tag = "Storage",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Get user storage quota", body = QuotaDto))
)]
pub async fn get_quota(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<QuotaDto>> {
    let quota = state.storage_service.get_quota(&auth.user_id).await?;
    Ok(Json(quota))
}

#[utoipa::path(
    post,
    path = "/api/v1/storage/chunks/init",
    tag = "Chunked Upload",
    security(("bearer_auth" = [])),
    request_body = InitChunkUploadRequest,
    responses((status = 200, description = "Chunked upload initialized", body = ChunkUploadDto))
)]
pub async fn init_chunk_upload(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<InitChunkUploadRequest>,
) -> AppResult<Json<ChunkUploadDto>> {
    let res = state
        .storage_service
        .init_chunk_upload(&auth.user_id, payload)
        .await?;
    Ok(Json(res))
}

#[utoipa::path(
    post,
    path = "/api/v1/storage/chunks/{upload_id}/{chunk_index}",
    tag = "Chunked Upload",
    security(("bearer_auth" = [])),
    params(
        ("upload_id" = String, Path, description = "Upload session ID"),
        ("chunk_index" = i64, Path, description = "0-based chunk index")
    ),
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = 200, description = "Chunk uploaded", body = ChunkUploadDto))
)]
pub async fn upload_chunk(
    auth: AuthUser,
    State(state): State<AppState>,
    Path((upload_id, chunk_index)): Path<(String, i64)>,
    body: Bytes,
) -> AppResult<Json<ChunkUploadDto>> {
    let res = state
        .storage_service
        .upload_chunk(&auth.user_id, &upload_id, chunk_index, &body)
        .await?;
    Ok(Json(res))
}

#[utoipa::path(
    post,
    path = "/api/v1/storage/chunks/{upload_id}/complete",
    tag = "Chunked Upload",
    security(("bearer_auth" = [])),
    params(("upload_id" = String, Path, description = "Upload session ID")),
    responses((status = 200, description = "Chunked upload completed", body = FileDto))
)]
pub async fn complete_chunk_upload(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(upload_id): Path<String>,
) -> AppResult<Json<FileDto>> {
    let res = state
        .storage_service
        .complete_chunk_upload(&auth.user_id, &upload_id)
        .await?;
    Ok(Json(res))
}

#[utoipa::path(
    get,
    path = "/api/v1/storage/logs",
    tag = "Activity Logs",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "List user activity logs", body = [ActivityLogDto]))
)]
pub async fn list_activity_logs(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<ActivityLogDto>>> {
    let logs = state
        .storage_service
        .list_activity_logs(&auth.user_id)
        .await?;
    Ok(Json(logs))
}

#[utoipa::path(
    post,
    path = "/api/v1/storage/folders",
    tag = "Folders",
    security(("bearer_auth" = [])),
    request_body = CreateFolderRequest,
    responses((status = 200, description = "Folder created", body = FolderDto))
)]
pub async fn create_folder(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateFolderRequest>,
) -> AppResult<Json<FolderDto>> {
    let folder = state
        .storage_service
        .create_folder(&auth.user_id, payload)
        .await?;
    Ok(Json(folder))
}

#[derive(serde::Deserialize)]
pub struct FolderQuery {
    pub parent_id: Option<String>,
}

#[utoipa::path(
    get,
    path = "/api/v1/storage/folders",
    tag = "Folders",
    security(("bearer_auth" = [])),
    params(("parent_id" = Option<String>, Query, description = "Parent folder ID")),
    responses((status = 200, description = "List folders", body = [FolderDto]))
)]
pub async fn list_folders(
    auth: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<FolderQuery>,
) -> AppResult<Json<Vec<FolderDto>>> {
    let folders = state
        .storage_service
        .list_folders(&auth.user_id, query.parent_id.as_deref())
        .await?;
    Ok(Json(folders))
}

#[utoipa::path(
    delete,
    path = "/api/v1/storage/folders/{id}",
    tag = "Folders",
    security(("bearer_auth" = [])),
    params(("id" = String, Path, description = "Folder ID")),
    responses((status = 200, description = "Folder deleted"))
)]
pub async fn delete_folder(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    state.storage_service.delete_folder(&auth.user_id, &id).await?;
    Ok(Json(serde_json::json!({ "message": "Folder deleted" })))
}

#[utoipa::path(
    post,
    path = "/api/v1/storage/files/{id}/move",
    tag = "Folders",
    security(("bearer_auth" = [])),
    params(("id" = String, Path, description = "File ID")),
    request_body = MoveFileRequest,
    responses((status = 200, description = "File moved to folder"))
)]
pub async fn move_file(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<MoveFileRequest>,
) -> AppResult<StatusCode> {
    state
        .storage_service
        .move_file(&auth.user_id, &id, payload)
        .await?;
    Ok(StatusCode::OK)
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
