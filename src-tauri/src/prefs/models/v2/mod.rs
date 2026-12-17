use std::mem;

use eyre::Result;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Theme, WebviewWindow};
use window_vibrancy::*;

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
    #[allow(unused_variables)]
    pub fn apply_window_style(
        &self,
        app: &AppHandle,
        window: &WebviewWindow,
        dark_mode: bool,
    ) -> Result<()> {
        let window_style = &self.window_style;
        log::trace!("Applying window style: {window_style:?}, dark mode: {dark_mode:?}");

        app.set_theme(if dark_mode {
            Some(Theme::Dark)
        } else {
            Some(Theme::Light)
        });

        match window_style {
            #[cfg(target_os = "windows")]
            VisualStyle::Mica => {
                let _ = apply_mica(window, Some(dark_mode));
            }

            #[cfg(target_os = "windows")]
            VisualStyle::Acrylic => {
                let _ = apply_acrylic(window, None);
            }

            #[cfg(target_os = "macos")]
            VisualStyle::Vibrancy => {
                let window = window.clone();
                app.run_on_main_thread(move || {
                    apply_vibrancy(window, NSVisualEffectMaterial::HudWindow, None, None)
                        .expect("Failed to apply vibrancy");
                })?;
            }

            #[cfg(target_os = "macos")]
            VisualStyle::Glass => {
                let window = window.clone();
                app.run_on_main_thread(move || {
                    let window_ = window.clone();
                    let _ = window.with_webview(move |webview| {
                        use objc2_web_kit::WKWebView;
                        let webview: &WKWebView = unsafe { &*webview.inner().cast() };
                        let options = LiquidGlassOptions::new(NSGlassEffectViewStyle::Sidebar)
                            // .radius(26.0)
                            .interactive(true)
                            .content_view(webview);

                        apply_liquid_glass(&window_, options)
                            .expect("Failed to apply Liquid Glass");
                    });
                })?;
            }

            _ => {}
        };

        Ok(())
    }

    fn clear_window_style(&self, original: VisualStyle, app: &AppHandle) {
        use window_vibrancy::*;

        if self.window_style != original {
            for window in app.webview_windows().values() {
                match original {
                    #[cfg(target_os = "windows")]
                    VisualStyle::Mica => {
                        let _ = clear_mica(window);
                    }

                    #[cfg(target_os = "windows")]
                    VisualStyle::Acrylic => {
                        let _ = clear_acrylic(window);
                    }

                    #[cfg(target_os = "macos")]
                    VisualStyle::Vibrancy => {
                        let window = window.clone();
                        let _ = app.run_on_main_thread(move || {
                            let _ = clear_vibrancy(window);
                        });
                    }

                    #[cfg(target_os = "macos")]
                    VisualStyle::Glass => {
                        let window = window.clone();
                        let _ = app.run_on_main_thread(move || {
                            let _ = clear_liquid_glass(window);
                        });
                    }

                    _ => {}
                }
            }
        }
    }

    pub fn replace(&mut self, other: Self, app: &AppHandle) {
        let original = mem::replace(self, other);
        self.clear_window_style(original.window_style.clone(), app);

        app.set_theme(if self.dark_mode {
            Some(Theme::Dark)
        } else {
            Some(Theme::Light)
        });

        #[cfg(not(target_os = "windows"))]
        let visual_dirty = self.window_style != original.window_style;

        #[cfg(target_os = "windows")]
        let visual_dirty = (self.window_style != original.window_style)
            || (original.window_style == VisualStyle::Mica && original.dark_mode != self.dark_mode);

        if visual_dirty {
            for window in app.webview_windows().values() {
                let _ = self.apply_window_style(app, window, self.dark_mode);
            }
        }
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
