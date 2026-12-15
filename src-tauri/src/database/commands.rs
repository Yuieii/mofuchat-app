use tauri::AppHandle;

use crate::{
    database::{CommentRow, Query},
    error::{ResultExt, TauriResult},
    state::ManagerExt,
};

#[tauri::command]
pub async fn clear_comments_log(app: AppHandle) -> TauriResult<()> {
    app.app_state()
        .connection
        .clear_database(&app)
        .await
        .tauri()
}

#[tauri::command]
pub async fn query_comments(query: Query, app: AppHandle) -> TauriResult<Vec<CommentRow>> {
    app.app_state().connection.query(query).await.tauri()
}
