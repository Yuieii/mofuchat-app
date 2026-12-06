use serde::{Deserialize, Serialize};

pub mod niconama;
pub use niconama::NicoNamaConfig;

pub mod bilibili;
pub use bilibili::BilibiliConfig;

pub mod twitch;
pub use twitch::TwitchConfig;

pub mod mirrativ;
pub use mirrativ::MirrativConfig;

pub mod tiktok;
pub use tiktok::TiktokConfig;

pub mod mixch;
pub use mixch::MixchConfig;

pub mod youtube;
pub use youtube::YouTubeConfig;

use crate::comments::CommentPlatform;

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct PlatformConfig {
    pub common: PlatformCommonConfig,
    pub niconama: NicoNamaConfig,
    pub showroom: ShowroomConfig,
    pub bilibili: BilibiliConfig,
    pub twitter: TwitterConfig,
    pub twitch: TwitchConfig,
    pub youtube: YouTubeConfig,
    pub mirrativ: MirrativConfig,
    pub tiktok: TiktokConfig,
    pub mixch: MixchConfig,
    pub whowatch: WhoWatchConfig,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct ShowroomConfig {
    pub show_free_gift: bool,
    pub lowest_price: usize,
}

// #[deprecated(since = "0.1.0", note = "Deprecated by OneComme")]
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct TwitterConfig {
    pub blocks: String,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct PlatformCommonConfig {
    pub r#use: Vec<CommentPlatform>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub enum SystemMessageType {
    Success,
    Warning,
    Info,
    Error,
    Inherit,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct CommandViewOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_comment: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_free_gift: Option<bool>,
    pub enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snooze: Option<(usize, usize)>,
    pub speech: bool,
    #[serde(skip_serializing_if = "Option::is_none", rename = "type")]
    pub type_: Option<SystemMessageType>,
    #[serde(skip_serializing_if = "Option::is_none", alias = "useNotifation")]
    pub use_notification: Option<bool>,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct WhoWatchConfig {

}