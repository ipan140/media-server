use sqlx::{PgPool, Postgres, QueryBuilder};

use super::dto::{ActivityLogDto, ChunkUploadDto, FileDto, FileSearchQuery, FolderDto};
use crate::error::AppResult;

pub struct StorageRepository {
    db: PgPool,
}

impl StorageRepository {
    pub fn new(db: PgPool) -> Self {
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
            "INSERT INTO files (id, user_id, original_name, stored_path, mime_type, size_bytes) VALUES ($1, $2, $3, $4, $5, $6)",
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

    pub async fn search_files(
        &self,
        user_id: &str,
        query: &FileSearchQuery,
        limit: u32,
        offset: u32,
    ) -> AppResult<(Vec<FileDto>, i64)> {
        let mut qb: QueryBuilder<Postgres> = QueryBuilder::new(
            "SELECT DISTINCT f.id, f.user_id, f.original_name, f.stored_path, f.mime_type, f.size_bytes, f.share_token, CAST(f.deleted_at AS TEXT) as deleted_at, CAST(f.created_at AS TEXT) as created_at FROM files f ",
        );

        if query.tag.is_some() {
            qb.push("JOIN photos p ON p.file_id = f.id JOIN photo_tags pt ON pt.photo_id = p.id JOIN tags t ON t.id = pt.tag_id ");
        }

        qb.push("WHERE f.user_id = ");
        qb.push_bind(user_id);
        qb.push(" AND f.deleted_at IS NULL ");

        if let Some(q) = &query.q {
            qb.push("AND f.original_name ILIKE ");
            qb.push_bind(format!("%{}%", q));
            qb.push(" ");
        }
        if let Some(mime) = &query.mime_type {
            qb.push("AND f.mime_type ILIKE ");
            qb.push_bind(format!("{}%", mime));
            qb.push(" ");
        }
        if let Some(tag) = &query.tag {
            qb.push("AND t.name = ");
            qb.push_bind(tag);
            qb.push(" ");
        }

        qb.push("ORDER BY created_at DESC LIMIT ");
        qb.push_bind(limit as i64);
        qb.push(" OFFSET ");
        qb.push_bind(offset as i64);

        let items = qb.build_query_as::<FileDto>().fetch_all(&self.db).await?;
        let total = items.len() as i64;
        Ok((items, total))
    }

    pub async fn list_trash(&self, user_id: &str) -> AppResult<Vec<FileDto>> {
        let items = sqlx::query_as::<_, FileDto>(
            "SELECT id, user_id, original_name, stored_path, mime_type, size_bytes, share_token, CAST(deleted_at AS TEXT) as deleted_at, CAST(created_at AS TEXT) as created_at FROM files WHERE user_id = $1 AND deleted_at IS NOT NULL ORDER BY deleted_at DESC",
        )
        .bind(user_id)
        .fetch_all(&self.db)
        .await?;
        Ok(items)
    }

    pub async fn find_by_id(&self, id: &str) -> AppResult<Option<FileDto>> {
        let file = sqlx::query_as::<_, FileDto>(
            "SELECT id, user_id, original_name, stored_path, mime_type, size_bytes, share_token, CAST(deleted_at AS TEXT) as deleted_at, CAST(created_at AS TEXT) as created_at FROM files WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.db)
        .await?;
        Ok(file)
    }

    pub async fn find_by_share_token(&self, token: &str) -> AppResult<Option<FileDto>> {
        let file = sqlx::query_as::<_, FileDto>(
            "SELECT id, user_id, original_name, stored_path, mime_type, size_bytes, share_token, CAST(deleted_at AS TEXT) as deleted_at, CAST(created_at AS TEXT) as created_at FROM files WHERE share_token = $1 AND deleted_at IS NULL AND (share_expires_at IS NULL OR share_expires_at > NOW())",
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
        sqlx::query(
            "UPDATE files SET share_token = $1, share_expires_at = $2::timestamptz WHERE id = $3",
        )
        .bind(token)
        .bind(expires_at)
        .bind(id)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn soft_delete(&self, id: &str) -> AppResult<()> {
        sqlx::query("UPDATE files SET deleted_at = NOW() WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn restore_file(&self, id: &str) -> AppResult<()> {
        sqlx::query("UPDATE files SET deleted_at = NULL WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn delete_by_id(&self, id: &str) -> AppResult<()> {
        sqlx::query("DELETE FROM files WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn get_user_quota(&self, user_id: &str) -> AppResult<(i64, i64)> {
        let (used,): (i64,) = sqlx::query_as(
            "SELECT COALESCE(SUM(size_bytes), 0)::bigint FROM files WHERE user_id = $1 AND deleted_at IS NULL",
        )
        .bind(user_id)
        .fetch_one(&self.db)
        .await?;

        let (quota,): (i64,) = sqlx::query_as("SELECT quota_bytes FROM users WHERE id = $1")
            .bind(user_id)
            .fetch_one(&self.db)
            .await?;

        Ok((used, quota))
    }

    pub async fn insert_chunk_upload(
        &self,
        id: &str,
        user_id: &str,
        filename: &str,
        mime_type: &str,
        total_chunks: i64,
        temp_dir: &str,
    ) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO chunk_uploads (id, user_id, filename, mime_type, total_chunks, temp_dir) VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(id)
        .bind(user_id)
        .bind(filename)
        .bind(mime_type)
        .bind(total_chunks)
        .bind(temp_dir)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn get_chunk_upload(&self, id: &str) -> AppResult<Option<(String, String, String, String, i64, i64, String)>> {
        let row = sqlx::query_as::<_, (String, String, String, String, i64, i64, String)>(
            "SELECT id, user_id, filename, mime_type, total_chunks, uploaded_chunks, temp_dir FROM chunk_uploads WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.db)
        .await?;
        Ok(row)
    }

    pub async fn increment_chunk_count(&self, id: &str) -> AppResult<ChunkUploadDto> {
        sqlx::query("UPDATE chunk_uploads SET uploaded_chunks = uploaded_chunks + 1 WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;

        let dto = sqlx::query_as::<_, ChunkUploadDto>(
            "SELECT id, filename, total_chunks, uploaded_chunks FROM chunk_uploads WHERE id = $1",
        )
        .bind(id)
        .fetch_one(&self.db)
        .await?;
        Ok(dto)
    }

    pub async fn delete_chunk_upload(&self, id: &str) -> AppResult<()> {
        sqlx::query("DELETE FROM chunk_uploads WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn log_activity(
        &self,
        id: &str,
        user_id: &str,
        action: &str,
        target_id: Option<&str>,
        details: Option<&str>,
    ) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO activity_logs (id, user_id, action, target_id, details) VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(id)
        .bind(user_id)
        .bind(action)
        .bind(target_id)
        .bind(details)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn list_activity_logs(&self, user_id: &str, limit: u32) -> AppResult<Vec<ActivityLogDto>> {
        let logs = sqlx::query_as::<_, ActivityLogDto>(
            "SELECT id, user_id, action, target_id, details, CAST(created_at AS TEXT) as created_at FROM activity_logs WHERE user_id = $1 ORDER BY created_at DESC LIMIT $2",
        )
        .bind(user_id)
        .bind(limit as i64)
        .fetch_all(&self.db)
        .await?;
        Ok(logs)
    }

    pub async fn create_folder(
        &self,
        id: &str,
        user_id: &str,
        parent_id: Option<&str>,
        name: &str,
    ) -> AppResult<()> {
        sqlx::query("INSERT INTO folders (id, user_id, parent_id, name) VALUES ($1, $2, $3, $4)")
            .bind(id)
            .bind(user_id)
            .bind(parent_id)
            .bind(name)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn list_folders(&self, user_id: &str, parent_id: Option<&str>) -> AppResult<Vec<FolderDto>> {
        let folders = if let Some(pid) = parent_id {
            sqlx::query_as::<_, FolderDto>(
                "SELECT id, user_id, parent_id, name, CAST(created_at AS TEXT) as created_at FROM folders WHERE user_id = $1 AND parent_id = $2 ORDER BY name ASC",
            )
            .bind(user_id)
            .bind(pid)
            .fetch_all(&self.db)
            .await?
        } else {
            sqlx::query_as::<_, FolderDto>(
                "SELECT id, user_id, parent_id, name, CAST(created_at AS TEXT) as created_at FROM folders WHERE user_id = $1 AND parent_id IS NULL ORDER BY name ASC",
            )
            .bind(user_id)
            .fetch_all(&self.db)
            .await?
        };
        Ok(folders)
    }

    pub async fn move_file_to_folder(&self, file_id: &str, folder_id: Option<&str>) -> AppResult<()> {
        sqlx::query("UPDATE files SET folder_id = $1 WHERE id = $2")
            .bind(folder_id)
            .bind(file_id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn delete_folder(&self, user_id: &str, folder_id: &str) -> AppResult<()> {
        sqlx::query("DELETE FROM folders WHERE id = $1 AND user_id = $2")
            .bind(folder_id)
            .bind(user_id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
