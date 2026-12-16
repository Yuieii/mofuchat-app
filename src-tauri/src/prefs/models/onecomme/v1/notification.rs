use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct SoundConfig {
    pub enabled: bool,
    pub file: String,
    pub exclude_user: String,
    pub volume: f32,
    pub gift_sound_enabled: bool,
    pub gift_sound_file: String,
    pub gift_sound_volume: f32,
    pub new_comment_sound_enabled: bool,
    pub new_comment_sound_file: String,
    pub new_comment_sound_volume: f32,
    pub exclude_lowest_price_gift: bool,
    pub first_time_comment_sound_enabled: bool,
    pub first_time_comment_sound_file: String,
    pub first_time_comment_sound_volume: f32,
    pub device_id: String,
    pub notify_sound_enabled: bool,
    pub notify_sound_file: String,
    pub notify_sound_volume: f32,
    pub disconnect_sound_enabled: bool,
    pub disconnect_sound_file: String,
    pub disconnect_sound_volume: f32,
}

impl Default for SoundConfig {
    fn default() -> Self {
        Self {
            enabled: Default::default(),
            file: Default::default(),
            exclude_user: Default::default(),
            volume: 0.5,
            gift_sound_enabled: Default::default(),
            gift_sound_file: Default::default(),
            gift_sound_volume: 0.5,
            new_comment_sound_enabled: Default::default(),
            new_comment_sound_file: Default::default(),
            new_comment_sound_volume: 0.5,
            exclude_lowest_price_gift: Default::default(),
            first_time_comment_sound_enabled: Default::default(),
            first_time_comment_sound_file: Default::default(),
            first_time_comment_sound_volume: 0.5,
            device_id: Default::default(),
            notify_sound_enabled: Default::default(),
            notify_sound_file: Default::default(),
            notify_sound_volume: 0.5,
            disconnect_sound_enabled: Default::default(),
            disconnect_sound_file: Default::default(),
            disconnect_sound_volume: 0.5,
        }
    }
}

#[derive(Default, Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct NotifyConfig {
    pub enabled: bool,
    pub sound: bool,
    pub exclude_user: String,
}

#[derive(Default, Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct NotificationConfig {
    pub sound: SoundConfig,
    pub notify: NotifyConfig,
}
