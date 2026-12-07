use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateAlbumRequest {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct AlbumDto {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AddPhotoRequest {
    pub file_id: String,
    pub album_id: Option<String>,
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct PhotoDto {
    pub id: String,
    pub file_id: String,
    pub album_id: Option<String>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub thumbnail_path: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ResizeImageRequest {
    pub width: u32,
    pub height: u32,
    pub quality: Option<u8>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ResizeImageResponse {
    pub output_path: String,
    pub width: u32,
    pub height: u32,
}
