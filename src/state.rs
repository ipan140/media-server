use sqlx::SqlitePool;
use std::sync::Arc;

use crate::config::Config;
use crate::modules::{
    auth::service::AuthService,
    document::service::DocumentService,
    media_audio::service::AudioService,
    media_image::service::ImageService,
    storage::service::StorageService,
};

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub config: Arc<Config>,
    pub auth_service: Arc<AuthService>,
    pub storage_service: Arc<StorageService>,
    pub image_service: Arc<ImageService>,
    pub audio_service: Arc<AudioService>,
    pub document_service: Arc<DocumentService>,
}
