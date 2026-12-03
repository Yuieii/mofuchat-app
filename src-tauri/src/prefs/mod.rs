use std::{fs, mem};

use eyre::{OptionExt, Result};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use window_vibrancy::*;

pub mod commands;

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct SpeechConfig {
    voice: String,
    volume: f32,
    rate: f32,
    pitch: f32,
    speech_format: String,
    exclude_user: String,

    comment_length_limit: bool,
    comment_length: usize,

    name_length_limit: bool,
    name_length: usize,
}

impl SpeechConfig {
    pub fn replace(&mut self, other: Self, _app: &AppHandle) {
        let _ = mem::replace(self, other);
    }
}

impl Default for SpeechConfig {
    fn default() -> Self {
        SpeechConfig {
            voice: String::default(),
            volume: 1.0,
            rate: 1.0,
            pitch: 1.0,
            speech_format: "{comment}".into(),
            exclude_user: "".into(),

            comment_length_limit: true,
            comment_length: 50,
            name_length_limit: false,
            name_length: 10,
        }
    }
}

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

impl Default for AccentProfile {
    fn default() -> Self {
        Self {
            hue: 340.0,
            saturation: 27.0,
        }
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

impl MofuConfig {
    pub fn apply_window_style(
        &self,
        app: &AppHandle,
        window: &WebviewWindow,
        dark_mode: bool,
    ) -> Result<()> {
        let window_style = &self.window_style;
        log::trace!("Applying window style: {window_style:?}");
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
        self.clear_window_style(original.window_style, app);
    }
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct AppConfig {
    pub dark_mode: bool,
    pub lang: Language,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
pub enum Language {
    #[default]
    #[serde(rename = "en")]
    English,

    #[serde(rename = "zh_CN")]
    SimplifiedChinese,

    #[serde(rename = "zh_TW")]
    TraditionalChinese,

    #[serde(rename = "ja_JP")]
    Japanese,

    #[serde(untagged)]
    Other(String),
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
    pub mofu: MofuConfig,
}

impl Config {
    pub fn replace(&mut self, other: Self, app: &AppHandle) {
        let dark_dirty = self.app.dark_mode != other.app.dark_mode;

        #[cfg(not(target_os = "windows"))]
        let visual_dirty = self.mofu.window_style != other.mofu.window_style;

        #[cfg(target_os = "windows")]
        let visual_dirty = (self.mofu.window_style != other.mofu.window_style)
            || (self.mofu.window_style == VisualStyle::Mica && dark_dirty);

        self.speech.replace(other.speech, app);
        self.app.replace(other.app, app);
        self.mofu.replace(other.mofu, app);

        if visual_dirty {
            for window in app.webview_windows().values() {
                let _ = self
                    .mofu
                    .apply_window_style(app, window, self.app.dark_mode);
            }
        }
    }
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct RgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Service {
    pub id: String,
    pub name: String,
    pub url: String,
    pub color: RgbColor,
    pub enabled: bool,
    pub speech: bool,
}

#[derive(Default, Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct ConfigFile {
    pub config: Config,
    pub services: Vec<Service>,
}

impl ConfigFile {
    pub fn replace(&mut self, other: Self, app: &AppHandle) {
        self.config.replace(other.config, app);
        let _ = mem::replace(&mut self.services, other.services);
    }
}

#[derive(Default, Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct SpeechDictionary {
    pub dictionary: Vec<(String, String)>,
}

impl SpeechDictionary {
    pub fn factory() -> Self {
        Self {
            dictionary: vec![
                ("/https?:\\/\\/[-_.!~*\\'()a-zA-Z0-9;\\/?:\\@&=+\\$,%#\\u3000-\\u30FE\\u4e00-\\u9FA0\\uFF01-\\uFFE3]+/g".into(), "URL".into()),
                ("onecomme".into(), "わんこめ".into()),
                ("/wwwwww+/g".into(), "大草原".into()),
                ("/ｗｗｗｗｗｗ+/g".into(), "大草原".into()),
                ("/www+/g".into(), "草".into()),
                ("/ｗｗｗ+/g".into(), "草".into()),
                ("/w+$/".into(), "笑".into()),
                ("/ｗ+$/".into(), "笑".into()),
                ("/\\(ry$/".into(), "略".into()),
                ("/（ry$/".into(), "略".into()),
                ("/８８８+$/".into(), "パチパチパチ".into()),
                ("/888+$/".into(), "パチパチパチ".into()),
                ("/^gg$/".into(), "グッドゲーム".into()),
                ("おｋ".into(), "OK".into()),
                ("おk".into(), "OK".into()),
                ("初見".into(), "しょけん".into()),
                ("＾".into(), "".into()),
                ("^".into(), "".into()),
                ("§".into(), "".into()),
                ("´".into(), "".into()),
                ("¶".into(), "".into()),
                ("Ω".into(), "".into()),
                ("ω".into(), "".into()),
                ("Ж".into(), "".into()),
                ("З".into(), "".into()),
                ("Ф".into(), "".into()),
                ("д".into(), "".into()),
                ("/".into(), "".into()),
                ("‘".into(), "".into()),
                ("”".into(), "".into()),
                ("†".into(), "".into()),
                ("∀".into(), "".into()),
                ("∈".into(), "".into()),
                ("∋".into(), "".into()),
                ("∑".into(), "".into()),
                ("∞".into(), "".into()),
                ("∬".into(), "".into()),
                ("∮".into(), "".into()),
                ("∵".into(), "".into()),
                ("≡".into(), "".into()),
                ("⊂".into(), "".into()),
                ("⊃".into(), "".into()),
                ("⌒".into(), "".into()),
                ("■".into(), "".into()),
                ("□".into(), "".into()),
                ("▲".into(), "".into()),
                ("△".into(), "".into()),
                ("▼".into(), "".into()),
                ("▽".into(), "".into()),
                ("◆".into(), "".into()),
                ("◇".into(), "".into()),
                ("○".into(), "".into()),
                ("◎".into(), "".into()),
                ("●".into(), "".into()),
                ("★".into(), "".into()),
                ("☆".into(), "".into()),
                ("☠".into(), "".into()),
                ("♀".into(), "".into()),
                ("♂".into(), "".into()),
                ("♡".into(), "".into()),
                ("♥".into(), "".into()),
                ("♪".into(), "".into()),
                ("♭".into(), "".into()),
                ("♯".into(), "".into()),
                ("〃".into(), "".into()),
                ("〇".into(), "".into()),
                ("〓".into(), "".into()),
                ("ヽ".into(), "".into()),
                ("ヾ".into(), "".into()),
                ("㈲".into(), "".into()),
                ("彡".into(), "".into()),
                ("＃".into(), "".into()),
                ("＄".into(), "".into()),
                ("＊".into(), "".into()),
                ("＼".into(), "".into()),
                ("＿".into(), "".into()),
                ("￣".into(), "".into())
            ]
        }
    }

    pub fn replace(&mut self, other: Self, app: &AppHandle) {
        let _ = mem::replace(self, other);
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Prefs {
    pub config: ConfigFile,
    pub speech_dict: SpeechDictionary,
}

impl Prefs {
    pub fn make_default(app: &AppHandle) -> Prefs {
        let mut prefs = Self::default();
        let Some(locale) = tauri_plugin_os::locale() else {
            return prefs;
        };

        let language = if locale.starts_with("ja") {
            Language::Japanese
        } else if locale.starts_with("en") {
            Language::English
        } else if locale.starts_with("zh-Hant") {
            Language::TraditionalChinese
        } else if locale.starts_with("zh-TW") {
            Language::TraditionalChinese
        } else if locale.starts_with("zh") {
            Language::SimplifiedChinese
        } else {
            Language::Other(locale)
        };

        prefs.config.config.app.lang = language;
        prefs
    }

    pub fn try_from_local(app: &AppHandle) -> Result<Self> {
        let mut path = app.path().app_data_dir()?;
        let dir = path.clone();
        fs::create_dir_all(dir)?;

        let mut config_path = path.clone();
        config_path.push("config.json");

        let mut dict_path = path.clone();
        dict_path.push("speech.dict");

        let config_json = fs::read_to_string(&config_path)?;
        let config = serde_json::from_str(&config_json)?;

        let dict: SpeechDictionary = if fs::exists(&dict_path)? {
            let dict_json = fs::read_to_string(&dict_path)?;
            serde_json::from_str(&dict_json)?
        } else {
            let config_value: serde_json::Value = serde_json::from_str(config_json.as_str())?;

            let old_dict = config_value
                .as_object()
                .ok_or_eyre("Expected config.json to be an object")?
                .get("config")
                .ok_or_eyre("Expected 'config' to exist in config.json")?
                .as_object()
                .ok_or_eyre("Expected 'config' to be an object")?
                .get("speech")
                .ok_or_eyre("Expected 'speech' to exist in 'config'")?
                .clone();

            serde_json::from_value(old_dict)?
        };

        let prefs = Prefs {
            config,
            speech_dict: dict,
        };

        Ok(prefs)
    }

    pub fn try_from_onecomme(app: &AppHandle) -> Result<Self> {
        let mut path = app.path().data_dir()?;
        path.push("onecomme");

        let mut config_path = path.clone();
        config_path.push("config.json");

        let mut dict_path = path.clone();
        dict_path.push("speech.dict");

        log::trace!("OneComme config.json path: {:?}", &path);

        let config_json = fs::read_to_string(&config_path)?;
        let config = serde_json::from_str(&config_json)?;

        let dict: SpeechDictionary = if fs::exists(&dict_path)? {
            let dict_json = fs::read_to_string(&dict_path)?;
            serde_json::from_str(&dict_json)?
        } else {
            let config_value: serde_json::Value = serde_json::from_str(config_json.as_str())?;

            let old_dict = config_value
                .as_object()
                .ok_or_eyre("Expected config.json to be an object")?
                .get("config")
                .ok_or_eyre("Expected 'config' to exist in config.json")?
                .as_object()
                .ok_or_eyre("Expected 'config' to be an object")?
                .get("speech")
                .ok_or_eyre("Expected 'speech' to exist in 'config'")?
                .clone();

            serde_json::from_value(old_dict)?
        };

        let prefs = Prefs {
            config,
            speech_dict: dict,
        };

        Ok(prefs)
    }

    pub fn save(&self, app: &AppHandle) -> Result<()> {
        let mut path = app.path().app_data_dir()?;
        let dir = path.clone();
        fs::create_dir_all(dir)?;

        let mut config_path = path.clone();
        config_path.push("config.json");

        let mut dict_path = path.clone();
        dict_path.push("speech.dict");

        log::trace!("Saving config to {:?}", &config_path);
        let str = serde_json::to_string_pretty(&self.config)?;
        fs::write(config_path, str)?;

        log::trace!("Saving config to {:?}", &dict_path);
        let str = serde_json::to_string_pretty(&self.speech_dict)?;
        fs::write(dict_path, str)?;
        Ok(())
    }

    fn set(&mut self, value: Self, app: &AppHandle) -> Result<()> {
        self.config.replace(value.config, app);
        self.speech_dict.replace(value.speech_dict, app);
        self.save(app)
    }

    pub fn invalidate_frontend(app: &AppHandle, label: Option<String>) {
        let _ = app.emit(
            "mofu://settings/invalidated",
            label.unwrap_or("mofu://internal-backend".into()),
        );
    }

    pub fn get_service_by_id(&self, id: &str) -> Option<&Service> {
        self.config.services.iter().find(|s| s.id == id)
    }
}
