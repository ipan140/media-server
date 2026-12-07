use lofty::prelude::*;
use lofty::probe::Probe;
use std::sync::Arc;
use uuid::Uuid;

use super::{dto::TrackDto, repository::AudioRepository};
use crate::{
    error::{AppError, AppResult},
    modules::storage::service::StorageService,
};

pub struct AudioService {
    repo: AudioRepository,
    storage_service: Arc<StorageService>,
}

impl AudioService {
    pub fn new(repo: AudioRepository, storage_service: Arc<StorageService>) -> Self {
        Self {
            repo,
            storage_service,
        }
    }

    pub async fn register_track(&self, user_id: &str, file_id: &str) -> AppResult<TrackDto> {
        let file = self.storage_service.get_user_file(user_id, file_id).await?;
        let tagged_file = Probe::open(&file.stored_path)
            .map_err(|e| AppError::BadRequest(format!("Invalid audio file: {}", e)))?
            .read()
            .map_err(|e| AppError::BadRequest(format!("Failed to read audio tags: {}", e)))?;

        let properties = tagged_file.properties();
        let duration_secs = Some(properties.duration().as_secs() as i64);

        let tag = tagged_file.primary_tag().or_else(|| tagged_file.first_tag());
        let title = tag
            .and_then(|t| t.title().map(|s| s.to_string()))
            .unwrap_or_else(|| file.original_name.clone());
        let artist = tag.and_then(|t| t.artist().map(|s| s.to_string()));
        let album = tag.and_then(|t| t.album().map(|s| s.to_string()));

        let id = Uuid::new_v4().to_string();
        self.repo
            .insert_track(
                &id,
                file_id,
                user_id,
                &title,
                artist.as_deref(),
                album.as_deref(),
                duration_secs,
            )
            .await?;

        Ok(TrackDto {
            id,
            file_id: file_id.to_string(),
            user_id: user_id.to_string(),
            title,
            artist,
            album,
            duration_secs,
            created_at: chrono::Utc::now().to_rfc3339(),
        })
    }

    pub async fn list_tracks(&self, user_id: &str) -> AppResult<Vec<TrackDto>> {
        self.repo.list_tracks(user_id).await
    }

    pub async fn get_track_file_path(&self, user_id: &str, track_id: &str) -> AppResult<(String, String)> {
        let track = self
            .repo
            .find_by_id(track_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Track not found".into()))?;
        if track.user_id != user_id {
            return Err(AppError::Forbidden("Access denied".into()));
        }
        let file = self
            .storage_service
            .get_user_file(user_id, &track.file_id)
            .await?;
        Ok((file.stored_path, file.mime_type))
    }
}
