use std::mem;

use crate::{
    error::{ResultExt, TauriResult},
    prefs::Service,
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
    let _ = mem::replace(&mut onecomme.config.config.app, prefs.config.config.app);
    onecomme.config.config.ui.shown_landing = true;
    set_prefs(onecomme, window, app.clone()).await;
    Ok(get_prefs(app).await)
}

#[tauri::command]
pub async fn create_service(app: AppHandle) -> TauriResult<()> {
    let mut prefs = app.lock_prefs().await;
    let services = &mut prefs.config.services;
    services.insert(0, Service::default());
    prefs.save(&app).tauri()
}
