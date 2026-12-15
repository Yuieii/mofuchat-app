//! `v3` is just config value default value change.
//!
//! Since we never used that value before, we are safe to just set that to true for now.
//! (Assuming user did not disable some of them in OneComme)

use std::mem;

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use crate::prefs::onecomme;

use super::v2;

#[allow(unused_imports)]
pub use super::v2::{
    AccentProfile, AppTheme, Config, Language, PlatformConfig, RgbColor, Service, SpeechConfig,
    VisualStyle, AppConfig, UiConfig,
};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct ConfigFile {
    pub config: Config,
    pub services: Vec<Service>,
    pub version: usize,
}

impl From<onecomme::ConfigFile> for ConfigFile {
    fn from(value: onecomme::ConfigFile) -> Self {
        v2::ConfigFile::from(value).into()
    }
}

impl From<v2::ConfigFile> for ConfigFile {
    fn from(value: v2::ConfigFile) -> Self {
        Self {
            config: value.config,
            services: value.services,
            ..Default::default()
        }
    }
}

impl Default for ConfigFile {
    fn default() -> Self {
        Self {
            config: Default::default(),
            services: Default::default(),
            version: 3,
        }
    }
}

#[allow(dead_code)]
impl ConfigFile {
    pub fn replace(&mut self, other: Self, app: &AppHandle) {
        self.config.replace(other.config, app);
        let _ = mem::replace(&mut self.services, other.services);
    }
}
