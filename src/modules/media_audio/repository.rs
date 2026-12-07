use sqlx::SqlitePool;

use super::dto::TrackDto;
use crate::error::AppResult;

pub struct AudioRepository {
    db: SqlitePool,
}

impl AudioRepository {
    pub fn new(db: SqlitePool) -> Self {
        Self { db }
    }

    pub async fn insert_track(
        &self,
        id: &str,
        file_id: &str,
        user_id: &str,
        title: &str,
        artist: Option<&str>,
        album: Option<&str>,
        duration_secs: Option<i64>,
    ) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO tracks (id, file_id, user_id, title, artist, album, duration_secs) VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(file_id)
        .bind(user_id)
        .bind(title)
        .bind(artist)
        .bind(album)
        .bind(duration_secs)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn list_tracks(&self, user_id: &str) -> AppResult<Vec<TrackDto>> {
        let tracks = sqlx::query_as::<_, TrackDto>(
            "SELECT id, file_id, user_id, title, artist, album, duration_secs, CAST(created_at AS TEXT) as created_at FROM tracks WHERE user_id = ? ORDER BY created_at DESC",
        )
        .bind(user_id)
        .fetch_all(&self.db)
        .await?;
        Ok(tracks)
    }

    pub async fn find_by_id(&self, id: &str) -> AppResult<Option<TrackDto>> {
        let track = sqlx::query_as::<_, TrackDto>(
            "SELECT id, file_id, user_id, title, artist, album, duration_secs, CAST(created_at AS TEXT) as created_at FROM tracks WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.db)
        .await?;
        Ok(track)
    }
}
