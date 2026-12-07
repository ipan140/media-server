mod config;
mod error;
mod modules;
mod shared;
mod state;

use axum::Router;
use sqlx::sqlite::SqlitePoolOptions;
use std::{net::SocketAddr, sync::Arc};
use tower_http::cors::CorsLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use utoipa::{
    Modify, OpenApi,
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
};
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    config::Config,
    modules::{
        auth::{repository::AuthRepository, service::AuthService},
        document::{repository::DocumentRepository, service::DocumentService},
        media_audio::{repository::AudioRepository, service::AudioService},
        media_image::{repository::ImageRepository, service::ImageService},
        storage::{repository::StorageRepository, service::StorageService},
    },
    state::AppState,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "media_server=debug,tower_http=debug".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let cfg = Arc::new(Config::from_env());

    let db = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&cfg.database_url)
        .await?;

    sqlx::migrate!("./migrations").run(&db).await?;

    let auth_service = Arc::new(AuthService::new(
        AuthRepository::new(db.clone()),
        cfg.jwt_secret.clone(),
    ));
    let storage_service = Arc::new(StorageService::new(
        StorageRepository::new(db.clone()),
        cfg.storage_path.clone(),
    ));
    let image_service = Arc::new(ImageService::new(
        ImageRepository::new(db.clone()),
        storage_service.clone(),
        cfg.storage_path.clone(),
    ));
    let audio_service = Arc::new(AudioService::new(
        AudioRepository::new(db.clone()),
        storage_service.clone(),
    ));
    let document_service = Arc::new(DocumentService::new(
        DocumentRepository::new(db.clone()),
        storage_service.clone(),
        cfg.storage_path.clone(),
    ));

    let state = AppState {
        db,
        config: cfg.clone(),
        auth_service,
        storage_service,
        image_service,
        audio_service,
        document_service,
    };

    let app = Router::new()
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .nest("/api/v1", modules::api_routes())
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], cfg.port));
    tracing::info!("media_server listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            );
        }
    }
}

#[derive(OpenApi)]
#[openapi(
    paths(
        modules::auth::handler::register,
        modules::auth::handler::login,
        modules::storage::handler::upload,
        modules::storage::handler::list_files,
        modules::storage::handler::download,
        modules::storage::handler::create_share,
        modules::storage::handler::download_shared,
        modules::storage::handler::delete_file,
        modules::media_image::handler::create_album,
        modules::media_image::handler::list_albums,
        modules::media_image::handler::add_photo,
        modules::media_image::handler::list_album_photos,
        modules::media_image::handler::resize_image,
        modules::media_audio::handler::register_track,
        modules::media_audio::handler::list_tracks,
        modules::media_audio::handler::stream_track,
        modules::document::handler::merge_pdfs,
        modules::document::handler::split_pdf,
    ),
    components(schemas(
        modules::auth::dto::RegisterRequest,
        modules::auth::dto::LoginRequest,
        modules::auth::dto::AuthResponse,
        modules::auth::dto::UserDto,
        modules::storage::dto::FileDto,
        modules::storage::dto::ShareRequest,
        modules::storage::dto::ShareResponse,
        modules::media_image::dto::CreateAlbumRequest,
        modules::media_image::dto::AlbumDto,
        modules::media_image::dto::AddPhotoRequest,
        modules::media_image::dto::PhotoDto,
        modules::media_image::dto::ResizeImageRequest,
        modules::media_image::dto::ResizeImageResponse,
        modules::media_audio::dto::RegisterTrackRequest,
        modules::media_audio::dto::TrackDto,
        modules::document::dto::MergePdfRequest,
        modules::document::dto::SplitPdfRequest,
        modules::document::dto::PdfOperationResponse,
    )),
    modifiers(&SecurityAddon),
    info(title = "Media Server API", version = "1.0.0")
)]
struct ApiDoc;
