use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct MergePdfRequest {
    pub file_ids: Vec<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SplitPdfRequest {
    pub file_id: String,
    pub pages: Vec<u32>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PdfOperationResponse {
    pub output_path: String,
    pub page_count: usize,
}
