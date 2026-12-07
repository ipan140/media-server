use argon2::{
    Argon2,
    password_hash::{PasswordHasher, SaltString},
};
use sqlx::SqlitePool;
use uuid::Uuid;

pub async fn seed_demo_user(db: &SqlitePool) -> Result<(), Box<dyn std::error::Error>> {
    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(db)
        .await?;

    if count == 0 {
        let id = Uuid::new_v4().to_string();
        let salt = SaltString::encode_b64(Uuid::new_v4().as_bytes())
            .map_err(|e| format!("Salt error: {}", e))?;
        let hash = Argon2::default()
            .hash_password(b"password123", &salt)
            .map_err(|e| format!("Hash error: {}", e))?
            .to_string();

        sqlx::query("INSERT INTO users (id, username, email, password_hash) VALUES (?, ?, ?, ?)")
            .bind(&id)
            .bind("demo")
            .bind("demo@example.com")
            .bind(&hash)
            .execute(db)
            .await?;

        tracing::info!("Seeded demo user: demo@example.com / password123");
    }

    Ok(())
}
