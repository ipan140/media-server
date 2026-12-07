use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct RegisterTrackRequest {
    pub file_id: String,
}

#[derive(Debug, Serialize, FromRow, ToSchema)]
pub struct TrackDto {
    pub id: String,
    pub file_id: String,
    pub user_id: String,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration_secs: Option<i64>,
    pub created_at: String,
}
