use std::mem;

use crate::{
    error::{ResultExt, TauriResult},
    state::ManagerExt,
};
use tauri::{AppHandle, WebviewWindow};

use super::Prefs;

#[tauri::command]
pub async fn get_prefs(app: AppHandle) -> Prefs {
    app.lock_prefs().await.clone()
}

#[tauri::command]
pub async fn set_prefs(value: Prefs, window: WebviewWindow, app: AppHandle) {
    let mut prefs = app.lock_prefs().await;
    let _ = prefs.set(value, &app);

    Prefs::invalidate_frontend(&app, Some(window.label().into()));
}

#[tauri::command]
pub async fn overwrite_from_onecomme(window: WebviewWindow, app: AppHandle) -> TauriResult<Prefs> {
    let mut onecomme = Prefs::try_from_onecomme(&app).tauri()?;
    let prefs = app.lock_prefs().await.clone();
    let _ = mem::replace(&mut onecomme.config.config.mofu, prefs.config.config.mofu);
    onecomme.config.config.mofu.shown_landing = true;
    set_prefs(onecomme, window, app.clone()).await;
    Ok(get_prefs(app).await)
}
