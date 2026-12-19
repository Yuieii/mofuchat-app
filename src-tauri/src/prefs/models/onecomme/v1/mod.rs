use serde::{Deserialize, Serialize};

pub mod speech;
pub use speech::SpeechConfig;

pub mod app;
pub use app::AppConfig;

pub mod comment;
pub use comment::CommentConfig;

pub mod platform;
pub use platform::PlatformConfig;

pub mod ui;
pub use ui::UiConfig;

pub mod service;
pub use service::Service;

pub mod notification;
pub use notification::NotificationConfig;

pub mod integration;
pub use integration::IntegrationConfig;

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    pub speech: SpeechConfig,
    pub platform: PlatformConfig,
    pub ui: UiConfig,
    pub notification: NotificationConfig,
    pub integration: IntegrationConfig,
    pub app: AppConfig,
    pub comment: CommentConfig,
}

#[derive(Default, Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct ConfigFile {
    pub config: Config,
    pub services: Vec<Service>,
}
