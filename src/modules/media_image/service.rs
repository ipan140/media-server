use std::path::Path;
use uuid::Uuid;

use super::{
    dto::{AddPhotoRequest, AlbumDto, CreateAlbumRequest, PhotoDto, ResizeImageRequest, ResizeImageResponse},
    repository::ImageRepository,
};
use crate::{
    error::{AppError, AppResult},
    modules::storage::service::StorageService,
};
use std::sync::Arc;

pub struct ImageService {
    repo: ImageRepository,
    storage_service: Arc<StorageService>,
    storage_path: String,
}

impl ImageService {
    pub fn new(
        repo: ImageRepository,
        storage_service: Arc<StorageService>,
        storage_path: String,
    ) -> Self {
        Self {
            repo,
            storage_service,
            storage_path,
        }
    }

    pub async fn create_album(&self, user_id: &str, req: CreateAlbumRequest) -> AppResult<AlbumDto> {
        let id = Uuid::new_v4().to_string();
        self.repo
            .create_album(&id, user_id, &req.name, req.description.as_deref())
            .await?;

        Ok(AlbumDto {
            id,
            user_id: user_id.to_string(),
            name: req.name,
            description: req.description,
            created_at: chrono::Utc::now().to_rfc3339(),
        })
    }

    pub async fn list_albums(&self, user_id: &str) -> AppResult<Vec<AlbumDto>> {
        self.repo.list_albums(user_id).await
    }

    pub async fn add_photo(&self, user_id: &str, req: AddPhotoRequest) -> AppResult<PhotoDto> {
        let file = self
            .storage_service
            .get_user_file(user_id, &req.file_id)
            .await?;

        let img = image::open(&file.stored_path)
            .map_err(|e| AppError::BadRequest(format!("Invalid image file: {}", e)))?;
        let width = img.width() as i64;
        let height = img.height() as i64;

        let thumb = img.thumbnail(300, 300);
        let thumb_dir = Path::new(&self.storage_path).join("thumbnails");
        tokio::fs::create_dir_all(&thumb_dir).await?;
        let thumb_path = thumb_dir.join(format!("{}_thumb.jpg", Uuid::new_v4()));
        thumb
            .save(&thumb_path)
            .map_err(|e| AppError::Internal(format!("Failed to save thumbnail: {}", e)))?;

        let thumb_str = thumb_path.to_string_lossy().to_string();
        let photo_id = Uuid::new_v4().to_string();

        self.repo
            .create_photo(
                &photo_id,
                &req.file_id,
                req.album_id.as_deref(),
                Some(width),
                Some(height),
                Some(&thumb_str),
            )
            .await?;

        if let Some(tags) = req.tags {
            for tag in tags {
                let tag_id = Uuid::new_v4().to_string();
                self.repo.attach_tag(&photo_id, &tag_id, tag.trim()).await?;
            }
        }

        Ok(PhotoDto {
            id: photo_id,
            file_id: req.file_id,
            album_id: req.album_id,
            width: Some(width),
            height: Some(height),
            thumbnail_path: Some(thumb_str),
            created_at: chrono::Utc::now().to_rfc3339(),
        })
    }

    pub async fn list_album_photos(&self, album_id: &str) -> AppResult<Vec<PhotoDto>> {
        self.repo.list_photos_by_album(album_id).await
    }

    pub async fn resize_image(
        &self,
        user_id: &str,
        file_id: &str,
        req: ResizeImageRequest,
    ) -> AppResult<ResizeImageResponse> {
        let file = self.storage_service.get_user_file(user_id, file_id).await?;
        let img = image::open(&file.stored_path)
            .map_err(|e| AppError::BadRequest(format!("Invalid image: {}", e)))?;

        let resized = img.resize(req.width, req.height, image::imageops::FilterType::Lanczos3);
        let out_dir = Path::new(&self.storage_path).join("thumbnails");
        tokio::fs::create_dir_all(&out_dir).await?;
        let out_path = out_dir.join(format!("{}_resized.jpg", Uuid::new_v4()));

        resized
            .save(&out_path)
            .map_err(|e| AppError::Internal(format!("Failed to save resized image: {}", e)))?;

        Ok(ResizeImageResponse {
            output_path: out_path.to_string_lossy().to_string(),
            width: resized.width(),
            height: resized.height(),
        })
    }
}
