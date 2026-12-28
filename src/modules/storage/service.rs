use chrono::{Duration, Utc};
use std::path::Path;
use uuid::Uuid;

use super::{
    dto::{
        ActivityLogDto, ChunkUploadDto, CreateFolderRequest, FileDto, FileSearchQuery, FolderDto,
        InitChunkUploadRequest, MoveFileRequest, QuotaDto, ShareRequest, ShareResponse,
    },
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

    async fn check_quota(&self, user_id: &str, incoming_bytes: i64) -> AppResult<()> {
        let (used, quota) = self.repo.get_user_quota(user_id).await?;
        if used + incoming_bytes > quota {
            return Err(AppError::BadRequest(format!(
                "Storage quota exceeded (used: {} bytes, quota: {} bytes)",
                used, quota
            )));
        }
        Ok(())
    }

    async fn log(&self, user_id: &str, action: &str, target_id: Option<&str>, details: Option<&str>) {
        let _ = self
            .repo
            .log_activity(&Uuid::new_v4().to_string(), user_id, action, target_id, details)
            .await;
    }

    pub async fn upload_file(
        &self,
        user_id: &str,
        original_name: &str,
        mime_type: &str,
        data: &[u8],
    ) -> AppResult<FileDto> {
        let size_bytes = data.len() as i64;
        self.check_quota(user_id, size_bytes).await?;

        let saved_path = save_bytes(&self.storage_path, "uploads", original_name, data).await?;
        let stored_path = saved_path.to_string_lossy().to_string();
        let id = Uuid::new_v4().to_string();

        self.repo
            .insert_file(&id, user_id, original_name, &stored_path, mime_type, size_bytes)
            .await?;

        self.log(user_id, "UPLOAD", Some(&id), Some(original_name)).await;

        self.repo
            .find_by_id(&id)
            .await?
            .ok_or_else(|| AppError::Internal("Failed to fetch uploaded file".into()))
    }

    pub async fn search_files(
        &self,
        user_id: &str,
        query: FileSearchQuery,
    ) -> AppResult<PaginatedResponse<FileDto>> {
        let params = PaginationParams {
            page: query.page,
            limit: query.limit,
        };
        let (items, total) = self
            .repo
            .search_files(user_id, &query, params.limit(), params.offset())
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
        let file = self.get_user_file(user_id, file_id).await?;
        let token = Uuid::new_v4().to_string();
        let expires_at = req
            .expires_in_hours
            .map(|h| (Utc::now() + Duration::hours(h)).format("%Y-%m-%d %H:%M:%S").to_string());

        self.repo
            .set_share_token(file_id, &token, expires_at)
            .await?;

        self.log(user_id, "SHARE", Some(file_id), Some(&file.original_name)).await;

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

    pub async fn soft_delete_file(&self, user_id: &str, file_id: &str) -> AppResult<()> {
        let file = self.get_user_file(user_id, file_id).await?;
        self.repo.soft_delete(file_id).await?;
        self.log(user_id, "TRASH", Some(file_id), Some(&file.original_name)).await;
        Ok(())
    }

    pub async fn list_trash(&self, user_id: &str) -> AppResult<Vec<FileDto>> {
        self.repo.list_trash(user_id).await
    }

    pub async fn restore_file(&self, user_id: &str, file_id: &str) -> AppResult<()> {
        let file = self.get_user_file(user_id, file_id).await?;
        self.repo.restore_file(file_id).await?;
        self.log(user_id, "RESTORE", Some(file_id), Some(&file.original_name)).await;
        Ok(())
    }

    pub async fn permanent_delete_file(&self, user_id: &str, file_id: &str) -> AppResult<()> {
        let file = self.get_user_file(user_id, file_id).await?;
        delete_file_if_exists(&file.stored_path).await?;
        self.repo.delete_by_id(file_id).await?;
        self.log(user_id, "DELETE_PERMANENT", Some(file_id), Some(&file.original_name)).await;
        Ok(())
    }

    pub async fn get_quota(&self, user_id: &str) -> AppResult<QuotaDto> {
        let (used_bytes, quota_bytes) = self.repo.get_user_quota(user_id).await?;
        Ok(QuotaDto {
            used_bytes,
            quota_bytes,
            remaining_bytes: (quota_bytes - used_bytes).max(0),
        })
    }

    pub async fn init_chunk_upload(
        &self,
        user_id: &str,
        req: InitChunkUploadRequest,
    ) -> AppResult<ChunkUploadDto> {
        let id = Uuid::new_v4().to_string();
        let mime = req.mime_type.unwrap_or_else(|| {
            mime_guess::from_path(&req.filename)
                .first_or_octet_stream()
                .to_string()
        });
        let temp_dir = Path::new(&self.storage_path).join("temp").join(&id);
        tokio::fs::create_dir_all(&temp_dir).await?;

        self.repo
            .insert_chunk_upload(
                &id,
                user_id,
                &req.filename,
                &mime,
                req.total_chunks,
                &temp_dir.to_string_lossy(),
            )
            .await?;

        Ok(ChunkUploadDto {
            id,
            filename: req.filename,
            total_chunks: req.total_chunks,
            uploaded_chunks: 0,
        })
    }

    pub async fn upload_chunk(
        &self,
        user_id: &str,
        upload_id: &str,
        chunk_index: i64,
        data: &[u8],
    ) -> AppResult<ChunkUploadDto> {
        let (_, owner_id, _, _, _, _, temp_dir) = self
            .repo
            .get_chunk_upload(upload_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Chunk upload session not found".into()))?;

        if owner_id != user_id {
            return Err(AppError::Forbidden("Access denied".into()));
        }

        let chunk_path = Path::new(&temp_dir).join(format!("chunk_{}", chunk_index));
        tokio::fs::write(&chunk_path, data).await?;
        self.repo.increment_chunk_count(upload_id).await
    }

    pub async fn complete_chunk_upload(&self, user_id: &str, upload_id: &str) -> AppResult<FileDto> {
        let (_, owner_id, filename, mime_type, total_chunks, _, temp_dir) = self
            .repo
            .get_chunk_upload(upload_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Chunk upload session not found".into()))?;

        if owner_id != user_id {
            return Err(AppError::Forbidden("Access denied".into()));
        }

        let mut merged = Vec::new();
        for i in 0..total_chunks {
            let chunk_path = Path::new(&temp_dir).join(format!("chunk_{}", i));
            let bytes = tokio::fs::read(&chunk_path).await.map_err(|_| {
                AppError::BadRequest(format!("Missing chunk {}", i))
            })?;
            merged.extend_from_slice(&bytes);
        }

        let file = self
            .upload_file(user_id, &filename, &mime_type, &merged)
            .await?;

        let _ = tokio::fs::remove_dir_all(&temp_dir).await;
        self.repo.delete_chunk_upload(upload_id).await?;
        Ok(file)
    }

    pub async fn list_activity_logs(&self, user_id: &str) -> AppResult<Vec<ActivityLogDto>> {
        self.repo.list_activity_logs(user_id, 50).await
    }

    pub async fn create_folder(&self, user_id: &str, req: CreateFolderRequest) -> AppResult<FolderDto> {
        let id = Uuid::new_v4().to_string();
        self.repo
            .create_folder(&id, user_id, req.parent_id.as_deref(), &req.name)
            .await?;
        self.log(user_id, "CREATE_FOLDER", Some(&id), Some(&req.name)).await;
        Ok(FolderDto {
            id,
            user_id: user_id.to_string(),
            parent_id: req.parent_id,
            name: req.name,
            created_at: Utc::now().to_rfc3339(),
        })
    }

    pub async fn list_folders(&self, user_id: &str, parent_id: Option<&str>) -> AppResult<Vec<FolderDto>> {
        self.repo.list_folders(user_id, parent_id).await
    }

    pub async fn move_file(&self, user_id: &str, file_id: &str, req: MoveFileRequest) -> AppResult<()> {
        let _ = self.get_user_file(user_id, file_id).await?;
        self.repo
            .move_file_to_folder(file_id, req.folder_id.as_deref())
            .await?;
        Ok(())
    }

    pub async fn delete_folder(&self, user_id: &str, folder_id: &str) -> AppResult<()> {
        self.repo.delete_folder(user_id, folder_id).await?;
        self.log(user_id, "DELETE_FOLDER", Some(folder_id), None).await;
        Ok(())
    }
}
