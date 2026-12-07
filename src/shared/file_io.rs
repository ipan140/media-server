use std::path::{Path, PathBuf};
use tokio::fs;
use uuid::Uuid;

use crate::error::AppResult;

pub fn sanitize_filename(name: &str) -> String {
    let base = Path::new(name)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("file");

    base.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

pub async fn save_bytes(base_dir: &str, subdir: &str, filename: &str, data: &[u8]) -> AppResult<PathBuf> {
    let safe_name = sanitize_filename(filename);
    let unique_name = format!("{}_{}", Uuid::new_v4(), safe_name);
    let dir = Path::new(base_dir).join(subdir);
    fs::create_dir_all(&dir).await?;
    let full_path = dir.join(unique_name);
    fs::write(&full_path, data).await?;
    Ok(full_path)
}

pub async fn delete_file_if_exists(path: &str) -> AppResult<()> {
    let p = Path::new(path);
    if fs::try_exists(p).await.unwrap_or(false) {
        fs::remove_file(p).await?;
    }
    Ok(())
}
