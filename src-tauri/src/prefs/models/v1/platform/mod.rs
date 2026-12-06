use serde::{Deserialize, Serialize};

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

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct TwitchConfig {
    pub speech_emote: bool,
    pub allow_subscribers_icon: bool,
    #[serde(rename = "useBetterTTV")]
    pub use_better_ttv: bool,
    #[serde(rename = "use7TV")]
    pub use_7tv: bool,
    pub use_franker_face_z: bool,
    pub get_channel_point_message: bool,
    pub export_channel_point_message: bool,
    pub export_channel_point_message_with_user_input: bool,
    pub show_auto_moderated_item: bool,
    pub output_auto_moderated_comment: bool,
    pub speech_auto_moderated_comment: bool,

    pub shared_chat_speech_foreign_comment: bool,
}

impl Default for TwitchConfig {
    fn default() -> Self {
        Self {
            speech_emote: true,
            allow_subscribers_icon: true,
            use_better_ttv: false,
            use_7tv: false,
            use_franker_face_z: false,
            get_channel_point_message: true,
            export_channel_point_message: true,
            export_channel_point_message_with_user_input: true,
            show_auto_moderated_item: false,
            output_auto_moderated_comment: false,
            speech_auto_moderated_comment: false,
            shared_chat_speech_foreign_comment: true,
        }
    }
}

impl From<onecomme::platform::TwitchConfig> for TwitchConfig {
    fn from(value: onecomme::platform::TwitchConfig) -> Self {
        Self {
            speech_emote: value.speech_emote,
            allow_subscribers_icon: value.allow_subscribers_icon,
            use_better_ttv: value.use_better_ttv,
            use_7tv: value.use_7tv,
            use_franker_face_z: value.use_franker_face_z,
            get_channel_point_message: value.get_channel_point_message,
            export_channel_point_message: value.export_channel_point_message,
            export_channel_point_message_with_user_input: value.export_channel_point_message_with_user_input,
            show_auto_moderated_item: value.show_auto_moderated_item,
            output_auto_moderated_comment: value.output_auto_moderated_comment,
            speech_auto_moderated_comment: value.speech_auto_moderated_comment,
            ..Default::default()
        }
    }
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