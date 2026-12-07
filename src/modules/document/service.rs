use lopdf::{Document, Object, ObjectId};
use std::{collections::BTreeMap, path::Path, sync::Arc};
use uuid::Uuid;

use super::{
    dto::{MergePdfRequest, PdfOperationResponse, SplitPdfRequest},
    repository::DocumentRepository,
};
use crate::{
    error::{AppError, AppResult},
    modules::storage::service::StorageService,
};

pub struct DocumentService {
    _repo: DocumentRepository,
    storage_service: Arc<StorageService>,
    storage_path: String,
}

impl DocumentService {
    pub fn new(
        repo: DocumentRepository,
        storage_service: Arc<StorageService>,
        storage_path: String,
    ) -> Self {
        Self {
            _repo: repo,
            storage_service,
            storage_path,
        }
    }

    pub async fn merge_pdfs(
        &self,
        user_id: &str,
        req: MergePdfRequest,
    ) -> AppResult<PdfOperationResponse> {
        if req.file_ids.len() < 2 {
            return Err(AppError::BadRequest(
                "At least 2 PDF files are required to merge".into(),
            ));
        }

        let mut documents = Vec::new();
        for fid in &req.file_ids {
            let file = self.storage_service.get_user_file(user_id, fid).await?;
            let doc = Document::load(&file.stored_path)
                .map_err(|e| AppError::BadRequest(format!("Failed to load PDF {}: {}", fid, e)))?;
            documents.push(doc);
        }

        let mut max_id = 1;
        let mut documents_pages: BTreeMap<ObjectId, Object> = BTreeMap::new();
        let mut documents_objects: BTreeMap<ObjectId, Object> = BTreeMap::new();
        let mut merged_doc = Document::with_version("1.5");

        for mut doc in documents {
            doc.renumber_objects_with(max_id);
            max_id = doc.max_id + 1;

            for (_, object_id) in doc.get_pages() {
                if let Ok(obj) = doc.get_object(object_id) {
                    documents_pages.insert(object_id, obj.clone());
                }
            }
            documents_objects.extend(doc.objects);
        }

        let catalog_id = merged_doc.add_object(Object::Dictionary(lopdf::Dictionary::from_iter(vec![
            ("Type", Object::Name(b"Catalog".to_vec())),
        ])));
        let pages_id = merged_doc.add_object(Object::Dictionary(lopdf::Dictionary::from_iter(vec![
            ("Type", Object::Name(b"Pages".to_vec())),
        ])));

        for (object_id, object) in documents_objects {
            if !documents_pages.contains_key(&object_id) {
                merged_doc.objects.insert(object_id, object);
            }
        }

        let mut kids = Vec::new();
        for (object_id, mut object) in documents_pages {
            if let Ok(dict) = object.as_dict_mut() {
                dict.set("Parent", pages_id);
            }
            merged_doc.objects.insert(object_id, object);
            kids.push(Object::Reference(object_id));
        }

        let page_count = kids.len();
        if let Ok(pages_dict) = merged_doc.get_object_mut(pages_id).and_then(|o| o.as_dict_mut()) {
            pages_dict.set("Count", page_count as i64);
            pages_dict.set("Kids", kids);
        }
        if let Ok(cat_dict) = merged_doc.get_object_mut(catalog_id).and_then(|o| o.as_dict_mut()) {
            cat_dict.set("Pages", pages_id);
        }
        merged_doc.trailer.set("Root", catalog_id);

        let temp_dir = Path::new(&self.storage_path).join("temp");
        tokio::fs::create_dir_all(&temp_dir).await?;
        let out_path = temp_dir.join(format!("{}_merged.pdf", Uuid::new_v4()));
        merged_doc
            .save(&out_path)
            .map_err(|e| AppError::Internal(format!("Failed to save merged PDF: {}", e)))?;

        Ok(PdfOperationResponse {
            output_path: out_path.to_string_lossy().to_string(),
            page_count,
        })
    }

    pub async fn split_pdf(
        &self,
        user_id: &str,
        req: SplitPdfRequest,
    ) -> AppResult<PdfOperationResponse> {
        if req.pages.is_empty() {
            return Err(AppError::BadRequest("No pages specified".into()));
        }

        let file = self
            .storage_service
            .get_user_file(user_id, &req.file_id)
            .await?;
        let mut doc = Document::load(&file.stored_path)
            .map_err(|e| AppError::BadRequest(format!("Failed to load PDF: {}", e)))?;

        let all_pages = doc.get_pages();
        let pages_to_delete: Vec<u32> = all_pages
            .keys()
            .copied()
            .filter(|p| !req.pages.contains(p))
            .collect();

        doc.delete_pages(&pages_to_delete);
        let page_count = doc.get_pages().len();

        let temp_dir = Path::new(&self.storage_path).join("temp");
        tokio::fs::create_dir_all(&temp_dir).await?;
        let out_path = temp_dir.join(format!("{}_split.pdf", Uuid::new_v4()));
        doc.save(&out_path)
            .map_err(|e| AppError::Internal(format!("Failed to save split PDF: {}", e)))?;

        Ok(PdfOperationResponse {
            output_path: out_path.to_string_lossy().to_string(),
            page_count,
        })
    }
}
