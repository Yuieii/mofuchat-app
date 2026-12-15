use std::path::Path;
use std::path::PathBuf;

use eyre::Result;
use tauri::AppHandle;
use tauri::Manager;
use tokio::fs;

pub fn prepare_app_data_path(app: &AppHandle) -> Result<PathBuf> {
    let path = app.path().app_data_dir()?;
    std::fs::create_dir_all(path.clone())?;
    Ok(path)
}

pub fn onecomme_data_path(app: &AppHandle) -> Result<PathBuf> {
    let mut path = app.path().data_dir()?;
    path.push("onecomme");
    Ok(path)
}

pub async fn clear_dir<P: AsRef<Path>>(path: P) -> Result<()> {
    let mut iter = fs::read_dir(path).await?;
    while let Some(entry) = iter.next_entry().await? {
        let entry_path = entry.path();

        if entry.file_type().await?.is_dir() {
            fs::remove_dir_all(entry_path).await?;
        } else {
            fs::remove_file(entry_path).await?;
        }
    }

    Ok(())
}

pub async fn copy_if_exist(
    src: &impl AsRef<Path>,
    dst: &impl AsRef<Path>,
    filename: impl AsRef<Path>,
) -> Result<()> {
    let mut source = PathBuf::new();
    let mut destination = PathBuf::new();

    source.push(src);
    source.push(filename.as_ref());

    if !source.exists() {
        return Ok(());
    }

    destination.push(dst);
    destination.push(filename.as_ref());
    fs::copy(source, destination).await?;
    Ok(())
}

pub async fn copy_dir_all(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> Result<()> {
    fs::create_dir_all(&dst).await?;
    let mut iter = fs::read_dir(src).await?;
    while let Some(entry) = iter.next_entry().await? {
        let ty = entry.file_type().await?;
        if ty.is_dir() {
            Box::pin(copy_dir_all(
                entry.path(),
                dst.as_ref().join(entry.file_name()),
            ))
            .await?;
        } else {
            fs::copy(entry.path(), dst.as_ref().join(entry.file_name())).await?;
        }
    }
    Ok(())
}
