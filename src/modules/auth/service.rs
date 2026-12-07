use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
};
use chrono::{Duration, Utc};
use jsonwebtoken::{EncodingKey, Header, encode};
use uuid::Uuid;

use super::{
    dto::{AuthResponse, LoginRequest, PlanResponse, RegisterRequest, UpgradePlanRequest, UserDto},
    repository::AuthRepository,
};
use crate::{
    error::{AppError, AppResult},
    shared::middleware::Claims,
};

pub struct AuthService {
    repo: AuthRepository,
    jwt_secret: String,
}

impl AuthService {
    pub fn new(repo: AuthRepository, jwt_secret: String) -> Self {
        Self { repo, jwt_secret }
    }

    pub async fn register(&self, req: RegisterRequest) -> AppResult<AuthResponse> {
        if self.repo.find_by_email(&req.email).await?.is_some() {
            return Err(AppError::Conflict("Email already registered".into()));
        }

        let salt = SaltString::encode_b64(Uuid::new_v4().as_bytes())
            .map_err(|e| AppError::Internal(e.to_string()))?;
        let password_hash = Argon2::default()
            .hash_password(req.password.as_bytes(), &salt)
            .map_err(|e| AppError::Internal(e.to_string()))?
            .to_string();

        let id = Uuid::new_v4().to_string();
        self.repo
            .create_user(&id, &req.username, &req.email, &password_hash)
            .await?;

        let token = self.generate_token(&id, &req.username)?;
        Ok(AuthResponse {
            token,
            user: UserDto {
                id,
                username: req.username,
                email: req.email,
            },
        })
    }

    pub async fn login(&self, req: LoginRequest) -> AppResult<AuthResponse> {
        let user = self
            .repo
            .find_by_email(&req.email)
            .await?
            .ok_or_else(|| AppError::Unauthorized("Invalid email or password".into()))?;

        let parsed_hash = PasswordHash::new(&user.password_hash)
            .map_err(|e| AppError::Internal(e.to_string()))?;

        Argon2::default()
            .verify_password(req.password.as_bytes(), &parsed_hash)
            .map_err(|_| AppError::Unauthorized("Invalid email or password".into()))?;

        let token = self.generate_token(&user.id, &user.username)?;
        Ok(AuthResponse {
            token,
            user: UserDto {
                id: user.id,
                username: user.username,
                email: user.email,
            },
        })
    }

    fn generate_token(&self, user_id: &str, username: &str) -> AppResult<String> {
        let exp = (Utc::now() + Duration::days(7)).timestamp() as usize;
        let claims = Claims {
            sub: user_id.to_string(),
            username: username.to_string(),
            exp,
        };
        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
        .map_err(|e| AppError::Internal(e.to_string()))
    }

    pub async fn upgrade_plan(&self, user_id: &str, req: UpgradePlanRequest) -> AppResult<PlanResponse> {
        let (plan, quota_bytes, expires_at) = match req.plan.as_str() {
            "pro" => (
                "pro",
                100 * 1024 * 1024 * 1024_i64, // 100 GB
                Some((Utc::now() + Duration::days(30)).format("%Y-%m-%d %H:%M:%S").to_string()),
            ),
            "free" => ("free", 1024 * 1024 * 1024_i64, None), // 1 GB
            _ => return Err(AppError::BadRequest("Invalid plan. Use 'free' or 'pro'".into())),
        };

        self.repo
            .update_plan(user_id, plan, quota_bytes, expires_at)
            .await?;
        self.repo.get_plan(user_id).await
    }

    pub async fn get_plan(&self, user_id: &str) -> AppResult<PlanResponse> {
        self.repo.get_plan(user_id).await
    }
}
