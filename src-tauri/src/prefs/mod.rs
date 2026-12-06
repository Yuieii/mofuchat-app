use std::{fs, mem};

use eyre::{OptionExt, Result};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

mod models;
pub use models::*;
pub mod commands;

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
        let config = ConfigFile::migrate_json(&config_json, app)?;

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
        let config = serde_json::from_str::<models::onecomme::ConfigFile>(&config_json)?;
        let config = ConfigFile::from(config);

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
