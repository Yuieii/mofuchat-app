use serde::{Deserialize, Serialize};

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
    pub reject_channel_point_speech: bool,
}

impl Default for TwitchConfig {
    fn default() -> Self {
        Self {
            speech_emote: true,
            allow_subscribers_icon: false,
            use_7tv: false,
            use_better_ttv: false,
            use_franker_face_z: false,
            get_channel_point_message: true,
            export_channel_point_message: true,
            export_channel_point_message_with_user_input: true,
            show_auto_moderated_item: false,
            output_auto_moderated_comment: false,
            speech_auto_moderated_comment: false,
            reject_channel_point_speech: false,
        }
    }
}
