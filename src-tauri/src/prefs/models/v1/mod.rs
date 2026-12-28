use std::ops::{Deref, DerefMut};

use serde::{Deserialize, Serialize};

use crate::prefs::models::onecomme;

mod platform;
pub use platform::PlatformConfig;

pub use super::onecomme::{Service, SpeechConfig, app::Language, service::RgbColor};

#[cfg(target_os = "windows")]
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum WindowsVisualStyle {
    Normal,
    #[default]
    Mica,
    Acrylic,
}

#[cfg(target_os = "macos")]
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum MacOsVisualStyle {
    Normal,
    #[default]
    Vibrancy,
    Glass,
}

#[cfg(target_os = "windows")]
pub type VisualStyle = WindowsVisualStyle;

#[cfg(target_os = "macos")]
pub type VisualStyle = MacOsVisualStyle;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AccentProfile {
    pub hue: f64,
    pub saturation: f64,
}

impl AccentProfile {
    pub fn default_saturate() -> Self {
        Self {
            hue: 326.2,
            saturation: 45.5,
        }
    }
}

impl Default for AccentProfile {
    fn default() -> Self {
        Self {
            hue: 336.2,
            saturation: 28.8,
        }
    }
}

#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Toggleable<T> {
    pub enabled: bool,
    #[serde(flatten)]
    pub data: T,
}

impl<T> Deref for Toggleable<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

impl<T> DerefMut for Toggleable<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.data
    }
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub enum AppTheme {
    #[default]
    Accent,
    Leonida,
    #[serde(untagged)]
    Other(String),
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct MofuConfig {
    pub theme: AppTheme,
    pub window_style: VisualStyle,
    pub accent_profile: AccentProfile,
    pub shown_landing: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct AppConfig {
    pub lang: Language,
    pub test_comments: String,
    pub dark_mode: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            lang: Default::default(),
            dark_mode: Default::default(),
            test_comments: onecomme::AppConfig::default_test_comments(),
        }
    }
}

impl From<onecomme::AppConfig> for AppConfig {
    fn from(value: onecomme::AppConfig) -> Self {
        Self {
            lang: value.lang,
            test_comments: value.test_comments,
            ..Default::default()
        }
    }
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    pub speech: SpeechConfig,
    pub app: AppConfig,
    pub platform: PlatformConfig,
    pub mofu: MofuConfig,
}

#[derive(Default, Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct ConfigFile {
    pub config: Config,
    pub services: Vec<Service>,
}

impl From<onecomme::ConfigFile> for ConfigFile {
    fn from(value: onecomme::ConfigFile) -> Self {
        Self {
            config: Config {
                speech: value.config.speech,
                app: value.config.app.into(),
                platform: value.config.platform.into(),
                mofu: MofuConfig::default(),
            },
            services: value.services,
        }
    }
}
