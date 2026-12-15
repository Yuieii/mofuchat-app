use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct UiConfig {
    pub dark_mode: bool,
    pub theme: String,
    pub open_chat_window: bool,
}
