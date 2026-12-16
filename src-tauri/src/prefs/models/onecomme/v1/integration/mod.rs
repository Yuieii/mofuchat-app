use std::mem;

use serde::{Deserialize, Serialize};

pub mod vts;
use tauri::AppHandle;
pub use vts::VtsConfig;

pub mod streamlabs;
pub use streamlabs::StreamlabsConfig;

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct IntegrationConfig {
    pub streamlabs: StreamlabsConfig,
    pub vts: VtsConfig,
}

impl IntegrationConfig {
    pub fn replace(&mut self, other: Self, _app: &AppHandle) {
        let _ = mem::replace(self, other);
    }
}