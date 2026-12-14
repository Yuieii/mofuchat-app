use std::mem;

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use super::onecomme;
use super::onecomme::platform::{
    PlatformCommonConfig,
    NicoNamaConfig,
    ShowroomConfig,
    BilibiliConfig,
    TwitterConfig,
    YouTubeConfig,
    MirrativConfig,
    TiktokConfig,
    MixchConfig,
    WhoWatchConfig,
};

pub mod twitch;
pub use twitch::TwitchConfig;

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

impl From<onecomme::PlatformConfig> for PlatformConfig {
    fn from(value: onecomme::PlatformConfig) -> Self {
        Self {
            common: value.common,
            niconama: value.niconama,
            showroom: value.showroom,
            bilibili: value.bilibili,
            twitter: value.twitter,
            twitch: value.twitch.into(),
            youtube: value.youtube,
            mirrativ: value.mirrativ,
            tiktok: value.tiktok,
            mixch: value.mixch,
            whowatch: value.whowatch,
        }
    }
}

impl PlatformConfig {
    pub fn replace(&mut self, other: Self, _app: &AppHandle) {
        let _ = mem::replace(self, other);
    }
}