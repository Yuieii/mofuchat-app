use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct YouTubeConfig {
    pub allow_members_icon: bool,
    pub allow_super_chat_icon: bool,
    pub show_auto_moderated_item: bool,
    pub show_all_chat: bool,
    pub output_auto_moderated_comment: bool,
    pub speech_auto_moderated_comment: bool,
    pub show_received_sponsorship_message: bool,
    pub get_survey: bool,
    pub speech_survey_result: bool,
    pub output_survey: bool,
    pub cut_handle_at: bool,
    pub get_username: bool,
}

impl Default for YouTubeConfig {
    fn default() -> Self {
        Self {
            allow_members_icon: false,
            allow_super_chat_icon: false,
            show_auto_moderated_item: false,
            show_all_chat: true,
            output_auto_moderated_comment: false,
            speech_auto_moderated_comment: false,
            show_received_sponsorship_message: true,
            get_survey: false,
            speech_survey_result: false,
            output_survey: false,
            cut_handle_at: false,
            get_username: false,
        }
    }
}
