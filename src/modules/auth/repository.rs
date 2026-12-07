use sqlx::SqlitePool;

use super::dto::UserRecord;
use crate::error::AppResult;

pub struct AuthRepository {
    db: SqlitePool,
}

impl AuthRepository {
    pub fn new(db: SqlitePool) -> Self {
        Self { db }
    }

    pub async fn create_user(
        &self,
        id: &str,
        username: &str,
        email: &str,
        password_hash: &str,
    ) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO users (id, username, email, password_hash) VALUES (?, ?, ?, ?)",
        )
        .bind(id)
        .bind(username)
        .bind(email)
        .bind(password_hash)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn find_by_email(&self, email: &str) -> AppResult<Option<UserRecord>> {
        let user = sqlx::query_as::<_, UserRecord>(
            "SELECT id, username, email, password_hash FROM users WHERE email = ?",
        )
        .bind(email)
        .fetch_optional(&self.db)
        .await?;
        Ok(user)
    }
}
