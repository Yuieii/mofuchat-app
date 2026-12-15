use serde::{Deserialize, Serialize};

use super::CommandViewOptions;

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct TiktokConfig {
    pub lowest_price: usize,
    pub show_notification: bool,
    pub share_as_free_gift_comment: bool,
    pub like_as_free_gift_comment: bool,
    pub command_options: CommandOptions,
}

impl Default for TiktokConfig {
    fn default() -> Self {
        Self {
            lowest_price: 5,
            show_notification: true,
            share_as_free_gift_comment: true,
            like_as_free_gift_comment: false,
            command_options: Default::default(),
        }
    }
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct CommandOptions {
    pub enter: Enter,
    pub like: Like,
    pub social: Social,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Enter(pub CommandViewOptions);

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Like(pub CommandViewOptions);

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Social(pub CommandViewOptions);
