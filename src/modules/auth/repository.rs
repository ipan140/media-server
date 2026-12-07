use sqlx::PgPool;

use super::dto::{PlanResponse, UserRecord};
use crate::error::AppResult;

pub struct AuthRepository {
    db: PgPool,
}

impl AuthRepository {
    pub fn new(db: PgPool) -> Self {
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
            "INSERT INTO users (id, username, email, password_hash) VALUES ($1, $2, $3, $4)",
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
            "SELECT id, username, email, password_hash FROM users WHERE email = $1",
        )
        .bind(email)
        .fetch_optional(&self.db)
        .await?;
        Ok(user)
    }

    pub async fn update_plan(
        &self,
        user_id: &str,
        plan: &str,
        quota_bytes: i64,
        expires_at: Option<String>,
    ) -> AppResult<()> {
        sqlx::query(
            "UPDATE users SET plan = $1, quota_bytes = $2, plan_expires_at = $3::timestamptz WHERE id = $4",
        )
        .bind(plan)
        .bind(quota_bytes)
        .bind(expires_at)
        .bind(user_id)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn get_plan(&self, user_id: &str) -> AppResult<PlanResponse> {
        let res = sqlx::query_as::<_, PlanResponse>(
            "SELECT plan, quota_bytes, CAST(plan_expires_at AS TEXT) as plan_expires_at FROM users WHERE id = $1",
        )
        .bind(user_id)
        .fetch_one(&self.db)
        .await?;
        Ok(res)
    }
}
