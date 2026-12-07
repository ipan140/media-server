use axum::{Json, extract::State};

use super::dto::{MergePdfRequest, PdfOperationResponse, SplitPdfRequest};
use crate::{error::AppResult, shared::middleware::AuthUser, state::AppState};

#[utoipa::path(
    post,
    path = "/api/v1/documents/pdf/merge",
    tag = "Documents",
    security(("bearer_auth" = [])),
    request_body = MergePdfRequest,
    responses((status = 200, description = "PDFs merged", body = PdfOperationResponse))
)]
pub async fn merge_pdfs(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<MergePdfRequest>,
) -> AppResult<Json<PdfOperationResponse>> {
    let res = state
        .document_service
        .merge_pdfs(&auth.user_id, payload)
        .await?;
    Ok(Json(res))
}

#[utoipa::path(
    post,
    path = "/api/v1/documents/pdf/split",
    tag = "Documents",
    security(("bearer_auth" = [])),
    request_body = SplitPdfRequest,
    responses((status = 200, description = "PDF split", body = PdfOperationResponse))
)]
pub async fn split_pdf(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<SplitPdfRequest>,
) -> AppResult<Json<PdfOperationResponse>> {
    let res = state
        .document_service
        .split_pdf(&auth.user_id, payload)
        .await?;
    Ok(Json(res))
}
