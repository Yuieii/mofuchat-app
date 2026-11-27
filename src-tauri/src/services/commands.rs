use std::{collections::VecDeque};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, WebviewWindow};

use thiserror::Error;

use super::ServiceEvent;
use crate::{comments::Comment, error::{FutureExt, ResultExt, TauriResult}, state::ManagerExt};
use crate::prefs::{Prefs, Service};

#[derive(Error, Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Error {
    #[error("Invalid service ID")]
    InvalidServiceId,
    #[error("Invalid service config")]
    InvalidServiceConfig,
    #[error("Unsupported URL")]
    UnsupportedURL,
    #[error("Unknown error")]
    Unknown,
}

#[tauri::command]
pub async fn fetch_comments_from_memory(app: AppHandle) -> VecDeque<Comment> {
    let comments = app.lock_comments().await;
    comments.clone()
}

#[tauri::command]
pub async fn delete_comment(app: AppHandle, id: String) -> TauriResult<()> {
    app.delete_comment(id).tauri().await?;
    Ok(())
}

#[tauri::command]
pub async fn clear_comments(app: AppHandle) -> TauriResult<()> {
    app.clear_comments().tauri().await?;
    Ok(())
}

#[tauri::command]
pub async fn check_supports_url(app: AppHandle, service: Service) -> bool {
    let Some(adapter) = app.app_state()
        .registry
        .resolve(&service)
        .await else
    {
        return false;
    };

    adapter.can_activate(&service).await
}

#[tauri::command]
pub async fn toggle_channel(app: AppHandle, service_id: String) -> TauriResult<()> {
    let mut tasks = app.lock_active_tasks().await;
    if let Some(old_handle) = tasks.remove(&service_id) {
        // old_handle.abort();
    }
    drop(tasks);

    let mut prefs = app.lock_prefs().await;
    let Some(service) = prefs
        .config
        .services
        .iter_mut()
        .find(|service| service.id == service_id)
    else {
        return Err(Error::InvalidServiceId.into());
    };

    let state = app.app_state();

    let adapter = state
        .registry
        .resolve(&service)
        .await
        .ok_or_else(|| Error::UnsupportedURL)?;

    if !service.enabled {
        adapter
            .dispose(service_id.clone())
            .await
            .or_else(|_| Err(Error::Unknown))?;
        
        return Ok(());
    }

    if !adapter.can_activate(&service).await {
        log::warn!("Cannot activate service {}", service_id);
        service.enabled = false;
        prefs.save(&app).tauri()?;
        Prefs::invalidate_frontend(&app, None);
        return Err(Error::InvalidServiceConfig.into());
    }

    log::info!("Activating service {}", service_id);

    let tx = app.service_tx().clone();
    let cid = service_id.clone();

    let handle = app.clone();
    let service = service.clone();
    let handle = tokio::spawn(async move {
        log::debug!("Running adapter for service: {service:?}");
        if let Err(err) = adapter.run(cid.clone()).await {
            let _ = tx.send(ServiceEvent::ServiceDisconnected { id: cid.clone() });
            log::error!("Error! {:?}", err);

            let mut prefs = handle.lock_prefs().await;
            let Some(service) = prefs
                .config
                .services
                .iter_mut()
                .find(|service| service.id == cid)
            else {
                return;
            };

            service.enabled = false;
            let _ = prefs.save(&handle);
            Prefs::invalidate_frontend(&handle, None);
        }
    });

    let mut tasks = app.lock_active_tasks().await;
    tasks.insert(service_id, handle);
    Ok(())
}
