use tokio::fs;

use eyre::Result;
use tauri::AppHandle;

use crate::{database::DatabaseManager, state::ManagerExt, utils};

pub mod commands;

pub async fn copy_templates(app: &AppHandle) -> Result<()> {
    let mut source = utils::onecomme_data_path(app)?;
    source.push("templates");
    if !source.exists() {
        return Ok(())
    }

    let mut destination = utils::prepare_app_data_path(app)?;
    destination.push("templates");
    fs::create_dir_all(destination.clone()).await?;

    utils::clear_dir(destination.clone()).await?;
    utils::copy_dir_all(source, destination).await?;
    Ok(())
}

pub async fn copy_comments_database(app: &AppHandle) -> Result<()> {
    let connection = &app.app_state().connection;
    let mut lock = connection.lock_connection().await;
    _ = lock.take();

    let source = utils::onecomme_data_path(app)?;
    let destination = utils::prepare_app_data_path(app)?;
    utils::copy_if_exist(&source, &destination, "comments.db").await?;
    utils::copy_if_exist(&source, &destination, "comments.db-shm").await?;
    utils::copy_if_exist(&source, &destination, "comments.db-wal").await?;
    
    *lock = Some(DatabaseManager::new_connection(app)?);
    Ok(())
}