use serde::{Deserialize, Serialize};

pub mod speech;
pub use speech::SpeechConfig;

pub mod app;
pub use app::AppConfig;

pub mod platform;
pub use platform::PlatformConfig;

pub mod ui;
pub use ui::UiConfig;

pub mod service;
pub use service::Service;

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    pub speech: SpeechConfig,
    pub app: AppConfig,
    pub platform: PlatformConfig,
    pub ui: UiConfig,
}

#[derive(Default, Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct ConfigFile {
    pub config: Config,
    pub services: Vec<Service>,
}