use std::sync::Arc;

use async_trait::async_trait;
use eyre::Result;
use futures_util::future::join_all;
use tauri::AppHandle;

use crate::prefs::Service;
use crate::services::youtube;
use crate::{services::twitch, state::ManagerExt};

#[async_trait]
pub trait ServiceAdapter: Send + Sync {
    async fn can_handle(&self, service: &Service) -> bool;
    async fn can_activate(&self, service: &Service) -> bool;
    async fn run(&self, service_id: String) -> Result<()>;
    async fn dispose(&self, service_id: String) -> Result<()>;
    async fn terminate(&self);
}

pub struct AdapterRegistry {
    adapters: Vec<Arc<dyn ServiceAdapter>>,
}

impl AdapterRegistry {
    pub fn new(app: AppHandle) -> Self {
        Self {
            adapters: vec![
                twitch::TwitchServiceAdapter::new_shared(app.clone()),
                youtube::YouTubeServiceAdapter::new_shared(app.clone()),
                // Arc::new(yo)
            ],
        }
    }

    pub async fn resolve(&self, service: &Service) -> Option<Arc<dyn ServiceAdapter>> {
        for adapter in &self.adapters {
            if adapter.can_handle(service).await {
                return Some(adapter.clone());
            }
        }

        None
    }

    pub async fn terminate(&self, app: &AppHandle) {
        log::trace!("Obtaining active tasks...");
        let tasks = app.lock_active_tasks().await;
        log::trace!("Terminating active tasks...");
        for task in tasks.values() {
            task.abort();
        }
        drop(tasks);

        log::trace!("Terminating active tasks complete");

        let futures: Vec<_> = self
            .adapters
            .iter()
            .map(|adapter| adapter.terminate())
            .collect();

        log::trace!("Terminating adapters");
        join_all(futures).await;
        log::trace!("All adapter terminated");
    }
}
