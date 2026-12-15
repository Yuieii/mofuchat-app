use tauri::AppHandle;

use crate::error::{ResultExt, TauriResult};

#[tauri::command]
pub async fn copy_templates(app: AppHandle) -> TauriResult<()> {
    super::copy_templates(&app).await.tauri()
}

#[tauri::command]
pub async fn copy_comments_database(app: AppHandle) -> TauriResult<()> {
    super::copy_comments_database(&app).await.tauri()
}
