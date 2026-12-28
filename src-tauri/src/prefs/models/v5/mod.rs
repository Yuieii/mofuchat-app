use std::mem;

use eyre::Result;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Theme, WebviewWindow};
use window_vibrancy::*;

use crate::prefs::{models::v1::Toggleable, onecomme::{self, CommentConfig}};

use super::v4;

pub use super::onecomme::IntegrationConfig;

use super::v4::notification::NotificationConfig;

#[allow(unused_imports)]
pub use super::v4::{
    AccentProfile, AppTheme, Language, PlatformConfig, RgbColor, Service, SpeechConfig,
    VisualStyle, AppConfig, notification
};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct UiConfig {
    pub theme: AppTheme,
    pub window_style: VisualStyle,
    pub accent_profile: AccentProfile,
    pub secondary_accent_profile: Toggleable<AccentProfile>,
    pub shown_landing: bool,
    pub dark_mode: bool,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            theme: Default::default(),
            window_style: Default::default(),
            accent_profile: Default::default(),
            secondary_accent_profile: Toggleable { enabled: true, data: AccentProfile::default_saturate() },
            shown_landing: Default::default(),
            dark_mode: Default::default(),
        }
    }
}

impl From<onecomme::UiConfig> for UiConfig {
    fn from(value: onecomme::UiConfig) -> Self {
        let mut ui = UiConfig::default();
        ui.dark_mode = value.dark_mode;
        ui
    }
}

impl From<v4::UiConfig> for UiConfig {
    fn from(value: v4::UiConfig) -> Self {
        Self {
            theme: value.theme,
            window_style: value.window_style,
            accent_profile: value.accent_profile.clone(),
            secondary_accent_profile: Toggleable {
                enabled: false,
                data: value.accent_profile
            },
            shown_landing: value.shown_landing,
            dark_mode: value.dark_mode,
        }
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
}

impl UiConfig {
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

impl From<v4::ConfigFile> for ConfigFile {
    fn from(value: v4::ConfigFile) -> Self {
        Self {
            config: Config {
                speech: value.config.speech,
                app: value.config.app,
                platform: value.config.platform,
                ui: value.config.ui.into(),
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
            version: 5,
        }
    }
}

impl ConfigFile {
    pub fn replace(&mut self, other: Self, app: &AppHandle) {
        self.config.replace(other.config, app);
        let _ = mem::replace(&mut self.services, other.services);
    }
}
