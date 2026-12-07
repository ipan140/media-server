use sqlx::PgPool;

use crate::error::AppResult;

pub struct PaymentRepository {
    db: PgPool,
}

impl PaymentRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn create_transaction(
        &self,
        order_id: &str,
        user_id: &str,
        plan: &str,
        amount_idr: i64,
        snap_token: &str,
        redirect_url: &str,
    ) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO payment_transactions (order_id, user_id, plan, amount_idr, snap_token, redirect_url) VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(order_id)
        .bind(user_id)
        .bind(plan)
        .bind(amount_idr)
        .bind(snap_token)
        .bind(redirect_url)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn update_status(&self, order_id: &str, status: &str) -> AppResult<Option<(String, String)>> {
        let row = sqlx::query_as::<_, (String, String)>(
            "UPDATE payment_transactions SET status = $1 WHERE order_id = $2 RETURNING user_id, plan",
        )
        .bind(status)
        .bind(order_id)
        .fetch_optional(&self.db)
        .await?;
        Ok(row)
    }
}
