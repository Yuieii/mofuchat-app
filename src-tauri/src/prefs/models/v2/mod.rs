use std::mem;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::prefs::models::{onecomme, v1};

pub use v1::{
    AccentProfile, AppTheme, PlatformConfig, RgbColor, Service, SpeechConfig, VisualStyle,
};

impl SpeechConfig {
    pub fn replace(&mut self, other: Self, _app: &AppHandle) {
        let _ = mem::replace(self, other);
    }
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct UiConfig {
    pub theme: AppTheme,
    pub window_style: VisualStyle,
    pub accent_profile: AccentProfile,
    pub shown_landing: bool,
    pub dark_mode: bool,
}

impl From<onecomme::UiConfig> for UiConfig {
    fn from(value: onecomme::UiConfig) -> Self {
        let mut ui = UiConfig::default();
        ui.dark_mode = value.dark_mode;
        ui
    }
}

impl UiConfig {
    pub fn replace(&mut self, other: Self, app: &AppHandle) {
        mem::replace(self, other);
    }
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
pub enum Language {
    #[default]
    #[serde(rename = "en")]
    English,

    #[serde(rename = "zh-Hans")]
    SimplifiedChinese,

    #[serde(rename = "zh-Hant")]
    TraditionalChinese,

    #[serde(rename = "ja-JP")]
    Japanese,

    #[serde(rename = "th-TH")]
    Thai,

    #[serde(untagged)]
    Other(String),
}

impl From<v1::Language> for Language {
    fn from(value: v1::Language) -> Self {
        match value {
            v1::Language::English => Language::English,
            v1::Language::SimplifiedChinese => Language::SimplifiedChinese,
            v1::Language::TraditionalChinese => Language::TraditionalChinese,
            v1::Language::Japanese => Language::Japanese,
            v1::Language::Thai => Language::Thai,
            v1::Language::Other(s) => Language::Other(s),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct AppConfig {
    pub lang: Language,
    pub logs: bool,
    pub developer_mode: bool,
    pub test_comments: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            lang: Default::default(),
            logs: true,
            developer_mode: Default::default(),
            test_comments: onecomme::AppConfig::default_test_comments(),
        }
    }
}

impl From<onecomme::AppConfig> for AppConfig {
    fn from(value: onecomme::AppConfig) -> Self {
        Self {
            lang: value.lang.into(),
            logs: value.logs,
            test_comments: value.test_comments,
            ..Default::default()
        }
    }
}

impl From<v1::AppConfig> for AppConfig {
    fn from(value: v1::AppConfig) -> Self {
        Self {
            lang: value.lang.into(),
            test_comments: value.test_comments,
            ..Default::default()
        }
    }
}

impl AppConfig {
    pub fn replace(&mut self, other: Self, _app: &AppHandle) {
        let _ = mem::replace(self, other);
    }
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    pub speech: SpeechConfig,
    pub app: AppConfig,
    pub platform: PlatformConfig,
    pub ui: UiConfig,
}

#[allow(dead_code)]
impl Config {
    pub fn replace(&mut self, other: Self, app: &AppHandle) {
        self.speech.replace(other.speech, app);
        self.app.replace(other.app, app);
        self.ui.replace(other.ui, app);
        self.platform.replace(other.platform, app);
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
            },
            services: value.services,
            ..Default::default()
        }
    }
}

impl From<v1::ConfigFile> for ConfigFile {
    fn from(value: v1::ConfigFile) -> Self {
        let ui = UiConfig {
            theme: value.config.mofu.theme,
            window_style: value.config.mofu.window_style,
            accent_profile: value.config.mofu.accent_profile,
            shown_landing: value.config.mofu.shown_landing,
            dark_mode: value.config.app.dark_mode,
        };

        Self {
            config: Config {
                speech: value.config.speech,
                app: value.config.app.into(),
                platform: Default::default(),
                ui,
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
            version: 2,
        }
    }
}
