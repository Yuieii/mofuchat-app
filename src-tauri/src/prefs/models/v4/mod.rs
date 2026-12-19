use std::mem;

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use crate::prefs::onecomme::{self, CommentConfig};

use super::v3;

pub mod notification;

use notification::NotificationConfig;

pub use super::onecomme::IntegrationConfig;

#[allow(unused_imports)]
pub use super::v3::{
    AccentProfile, AppTheme, Language, PlatformConfig, RgbColor, Service, SpeechConfig,
    VisualStyle, AppConfig, UiConfig,
};

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    pub speech: SpeechConfig,
    pub app: AppConfig,
    pub platform: PlatformConfig,
    pub ui: UiConfig,
    pub notification: NotificationConfig,
    pub integration: IntegrationConfig,
    pub comment: CommentConfig,
}

impl Config {
    pub fn replace(&mut self, other: Self, app: &AppHandle) {
        self.speech.replace(other.speech, app);
        self.app.replace(other.app, app);
        self.ui.replace(other.ui, app);
        self.platform.replace(other.platform, app);
        self.notification.replace(other.notification, app);
        self.integration.replace(other.integration, app);
        self.comment.replace(other.comment, app);
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct ConfigFile {
    pub config: Config,
    pub services: Vec<Service>,
    pub version: usize,
}

impl From<onecomme::ConfigFile> for ConfigFile {
    fn from(value: onecomme::ConfigFile) -> Self {
        Self {
            config: Config {
                speech: value.config.speech,
                app: value.config.app.into(),
                platform: value.config.platform.into(),
                ui: value.config.ui.into(),
                notification: value.config.notification.into(),
                integration: value.config.integration,
                comment: value.config.comment,
            },
            services: value.services,
            ..Default::default()
        }
    }
}

impl From<v3::ConfigFile> for ConfigFile {
    fn from(value: v3::ConfigFile) -> Self {
        Self {
            config: Config {
                speech: value.config.speech,
                app: value.config.app,
                platform: value.config.platform,
                ui: value.config.ui,
                ..Default::default()
            },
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
            version: 4,
        }
    }
}

impl ConfigFile {
    pub fn replace(&mut self, other: Self, app: &AppHandle) {
        self.config.replace(other.config, app);
        let _ = mem::replace(&mut self.services, other.services);
    }
}
