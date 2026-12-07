use chrono::{Duration, Utc};
use uuid::Uuid;

use super::{
    dto::{FileDto, ShareRequest, ShareResponse},
    repository::StorageRepository,
};
use crate::{
    error::{AppError, AppResult},
    shared::{
        file_io::{delete_file_if_exists, save_bytes},
        pagination::{PaginatedResponse, PaginationParams},
    },
};

pub struct StorageService {
    repo: StorageRepository,
    storage_path: String,
}

impl StorageService {
    pub fn new(repo: StorageRepository, storage_path: String) -> Self {
        Self { repo, storage_path }
    }

    pub async fn upload_file(
        &self,
        user_id: &str,
        original_name: &str,
        mime_type: &str,
        data: &[u8],
    ) -> AppResult<FileDto> {
        let saved_path = save_bytes(&self.storage_path, "uploads", original_name, data).await?;
        let stored_path = saved_path.to_string_lossy().to_string();
        let id = Uuid::new_v4().to_string();
        let size_bytes = data.len() as i64;

        self.repo
            .insert_file(&id, user_id, original_name, &stored_path, mime_type, size_bytes)
            .await?;

        self.repo
            .find_by_id(&id)
            .await?
            .ok_or_else(|| AppError::Internal("Failed to fetch uploaded file".into()))
    }

    pub async fn list_files(
        &self,
        user_id: &str,
        params: PaginationParams,
    ) -> AppResult<PaginatedResponse<FileDto>> {
        let (items, total) = self
            .repo
            .list_by_user(user_id, params.limit(), params.offset())
            .await?;
        Ok(PaginatedResponse {
            items,
            page: params.page(),
            limit: params.limit(),
            total,
        })
    }

    pub async fn get_user_file(&self, user_id: &str, file_id: &str) -> AppResult<FileDto> {
        let file = self
            .repo
            .find_by_id(file_id)
            .await?
            .ok_or_else(|| AppError::NotFound("File not found".into()))?;
        if file.user_id != user_id {
            return Err(AppError::Forbidden("Access denied".into()));
        }
        Ok(file)
    }

    pub async fn create_share_link(
        &self,
        user_id: &str,
        file_id: &str,
        req: ShareRequest,
    ) -> AppResult<ShareResponse> {
        let _ = self.get_user_file(user_id, file_id).await?;
        let token = Uuid::new_v4().to_string();
        let expires_at = req
            .expires_in_hours
            .map(|h| (Utc::now() + Duration::hours(h)).format("%Y-%m-%d %H:%M:%S").to_string());

        self.repo
            .set_share_token(file_id, &token, expires_at)
            .await?;

        Ok(ShareResponse {
            file_id: file_id.to_string(),
            share_url: format!("/api/v1/storage/shared/{}", token),
            share_token: token,
        })
    }

    pub async fn get_shared_file(&self, token: &str) -> AppResult<FileDto> {
        self.repo
            .find_by_share_token(token)
            .await?
            .ok_or_else(|| AppError::NotFound("Shared link invalid or expired".into()))
    }

    pub async fn delete_file(&self, user_id: &str, file_id: &str) -> AppResult<()> {
        let file = self.get_user_file(user_id, file_id).await?;
        delete_file_if_exists(&file.stored_path).await?;
        self.repo.delete_by_id(file_id).await?;
        Ok(())
    }
}
