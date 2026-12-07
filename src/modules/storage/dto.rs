use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct FileDto {
    pub id: String,
    pub user_id: String,
    pub original_name: String,
    pub stored_path: String,
    pub mime_type: String,
    pub size_bytes: i64,
    pub share_token: Option<String>,
    pub deleted_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct FileSearchQuery {
    pub q: Option<String>,
    pub mime_type: Option<String>,
    pub tag: Option<String>,
    pub page: Option<u32>,
    pub limit: Option<u32>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ShareRequest {
    pub expires_in_hours: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ShareResponse {
    pub file_id: String,
    pub share_token: String,
    pub share_url: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct QuotaDto {
    pub used_bytes: i64,
    pub quota_bytes: i64,
    pub remaining_bytes: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct InitChunkUploadRequest {
    pub filename: String,
    pub mime_type: Option<String>,
    pub total_chunks: i64,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct ChunkUploadDto {
    pub id: String,
    pub filename: String,
    pub total_chunks: i64,
    pub uploaded_chunks: i64,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct ActivityLogDto {
    pub id: String,
    pub user_id: String,
    pub action: String,
    pub target_id: Option<String>,
    pub details: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateFolderRequest {
    pub name: String,
    pub parent_id: Option<String>,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct FolderDto {
    pub id: String,
    pub user_id: String,
    pub parent_id: Option<String>,
    pub name: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MoveFileRequest {
    pub folder_id: Option<String>,
}
