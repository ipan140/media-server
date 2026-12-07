use sqlx::SqlitePool;

use super::dto::FileDto;
use crate::error::AppResult;

pub struct StorageRepository {
    db: SqlitePool,
}

impl StorageRepository {
    pub fn new(db: SqlitePool) -> Self {
        Self { db }
    }

    pub async fn insert_file(
        &self,
        id: &str,
        user_id: &str,
        original_name: &str,
        stored_path: &str,
        mime_type: &str,
        size_bytes: i64,
    ) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO files (id, user_id, original_name, stored_path, mime_type, size_bytes) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(user_id)
        .bind(original_name)
        .bind(stored_path)
        .bind(mime_type)
        .bind(size_bytes)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn list_by_user(
        &self,
        user_id: &str,
        limit: u32,
        offset: u32,
    ) -> AppResult<(Vec<FileDto>, i64)> {
        let items = sqlx::query_as::<_, FileDto>(
            "SELECT id, user_id, original_name, stored_path, mime_type, size_bytes, share_token, CAST(created_at AS TEXT) as created_at FROM files WHERE user_id = ? ORDER BY created_at DESC LIMIT ? OFFSET ?",
        )
        .bind(user_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.db)
        .await?;

        let (total,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM files WHERE user_id = ?")
            .bind(user_id)
            .fetch_one(&self.db)
            .await?;

        Ok((items, total))
    }

    pub async fn find_by_id(&self, id: &str) -> AppResult<Option<FileDto>> {
        let file = sqlx::query_as::<_, FileDto>(
            "SELECT id, user_id, original_name, stored_path, mime_type, size_bytes, share_token, CAST(created_at AS TEXT) as created_at FROM files WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.db)
        .await?;
        Ok(file)
    }

    pub async fn find_by_share_token(&self, token: &str) -> AppResult<Option<FileDto>> {
        let file = sqlx::query_as::<_, FileDto>(
            "SELECT id, user_id, original_name, stored_path, mime_type, size_bytes, share_token, CAST(created_at AS TEXT) as created_at FROM files WHERE share_token = ? AND (share_expires_at IS NULL OR share_expires_at > CURRENT_TIMESTAMP)",
        )
        .bind(token)
        .fetch_optional(&self.db)
        .await?;
        Ok(file)
    }

    pub async fn set_share_token(
        &self,
        id: &str,
        token: &str,
        expires_at: Option<String>,
    ) -> AppResult<()> {
        sqlx::query("UPDATE files SET share_token = ?, share_expires_at = ? WHERE id = ?")
            .bind(token)
            .bind(expires_at)
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn delete_by_id(&self, id: &str) -> AppResult<()> {
        sqlx::query("DELETE FROM files WHERE id = ?")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
