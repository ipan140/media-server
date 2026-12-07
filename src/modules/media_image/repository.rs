use sqlx::SqlitePool;

use super::dto::{AlbumDto, PhotoDto};
use crate::error::AppResult;

pub struct ImageRepository {
    db: SqlitePool,
}

impl ImageRepository {
    pub fn new(db: SqlitePool) -> Self {
        Self { db }
    }

    pub async fn create_album(
        &self,
        id: &str,
        user_id: &str,
        name: &str,
        description: Option<&str>,
    ) -> AppResult<()> {
        sqlx::query("INSERT INTO albums (id, user_id, name, description) VALUES (?, ?, ?, ?)")
            .bind(id)
            .bind(user_id)
            .bind(name)
            .bind(description)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn list_albums(&self, user_id: &str) -> AppResult<Vec<AlbumDto>> {
        let albums = sqlx::query_as::<_, AlbumDto>(
            "SELECT id, user_id, name, description, CAST(created_at AS TEXT) as created_at FROM albums WHERE user_id = ? ORDER BY created_at DESC",
        )
        .bind(user_id)
        .fetch_all(&self.db)
        .await?;
        Ok(albums)
    }

    pub async fn create_photo(
        &self,
        id: &str,
        file_id: &str,
        album_id: Option<&str>,
        width: Option<i64>,
        height: Option<i64>,
        thumbnail_path: Option<&str>,
    ) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO photos (id, file_id, album_id, width, height, thumbnail_path) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(file_id)
        .bind(album_id)
        .bind(width)
        .bind(height)
        .bind(thumbnail_path)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn attach_tag(&self, photo_id: &str, tag_id: &str, tag_name: &str) -> AppResult<()> {
        sqlx::query("INSERT OR IGNORE INTO tags (id, name) VALUES (?, ?)")
            .bind(tag_id)
            .bind(tag_name)
            .execute(&self.db)
            .await?;

        sqlx::query(
            "INSERT OR IGNORE INTO photo_tags (photo_id, tag_id) SELECT ?, id FROM tags WHERE name = ?",
        )
        .bind(photo_id)
        .bind(tag_name)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn list_photos_by_album(&self, album_id: &str) -> AppResult<Vec<PhotoDto>> {
        let photos = sqlx::query_as::<_, PhotoDto>(
            "SELECT id, file_id, album_id, width, height, thumbnail_path, CAST(created_at AS TEXT) as created_at FROM photos WHERE album_id = ? ORDER BY created_at DESC",
        )
        .bind(album_id)
        .fetch_all(&self.db)
        .await?;
        Ok(photos)
    }
}
