use std::mem;

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use crate::prefs::onecomme::{self, notification::NotifyConfig};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct SoundVariantConfig {
    pub enabled: bool,
    pub file: String,
    pub volume: f32,
}

impl Default for SoundVariantConfig {
    fn default() -> Self {
        Self {
            enabled: Default::default(),
            file: Default::default(),
            volume: 0.5,
        }
    }
}

#[derive(Default, Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct SoundConfig {
    pub main_sound: SoundVariantConfig,
    pub gift_sound: SoundVariantConfig,
    pub new_comment_sound: SoundVariantConfig,
    pub first_time_commment_sound: SoundVariantConfig,
    pub notify_sound: SoundVariantConfig,
    pub disconnect_sound: SoundVariantConfig,
    
    pub exclude_user: String,
    pub exclude_lowest_price_gift: bool,
    pub device_id: String,
}

impl From<onecomme::notification::SoundConfig> for SoundConfig {
    fn from(value: onecomme::notification::SoundConfig) -> Self {
        Self {
            main_sound: SoundVariantConfig { 
                enabled: value.enabled, 
                file: value.file, 
                volume: value.volume
            },
            gift_sound: SoundVariantConfig { 
                enabled: value.gift_sound_enabled, 
                file: value.gift_sound_file, 
                volume: value.gift_sound_volume,
            },
            new_comment_sound: SoundVariantConfig { 
                enabled: value.new_comment_sound_enabled, 
                file: value.new_comment_sound_file, 
                volume: value.new_comment_sound_volume 
            },
            first_time_commment_sound: SoundVariantConfig { 
                enabled: value.first_time_comment_sound_enabled, 
                file: value.first_time_comment_sound_file, 
                volume: value.first_time_comment_sound_volume 
            },
            notify_sound: SoundVariantConfig { 
                enabled: value.notify_sound_enabled, 
                file: value.notify_sound_file, 
                volume: value.notify_sound_volume,
            },
            disconnect_sound: SoundVariantConfig { 
                enabled: value.disconnect_sound_enabled, 
                file: value.disconnect_sound_file, 
                volume: value.disconnect_sound_volume,
            },
            exclude_user: value.exclude_user,
            exclude_lowest_price_gift: value.exclude_lowest_price_gift,
            device_id: value.device_id,
        }
    }
}

#[derive(Default, Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct NotificationConfig {
    pub sound: SoundConfig,
    pub notify: NotifyConfig,
}

impl From<onecomme::notification::NotificationConfig> for NotificationConfig {
    fn from(value: onecomme::notification::NotificationConfig) -> Self {
        Self {
            sound: value.sound.into(),
            notify: value.notify
        }
    }
}

impl NotificationConfig {
    pub fn replace(&mut self, other: Self, _app: &AppHandle) {
        let _ = mem::replace(self, other);
    }
}