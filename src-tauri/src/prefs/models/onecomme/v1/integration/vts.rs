use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct VtsConfig {
    pub auto_launch: bool,
    pub enabled: bool,
    pub exe_path: String,
    pub hostname: String,
    pub port: u16,
    pub tracking_enabled: bool,
    pub vts_object_global_max_items: usize,
}

impl Default for VtsConfig {
    fn default() -> Self {
        Self {
            auto_launch: Default::default(),
            enabled: Default::default(),
            exe_path: Default::default(),
            hostname: "localhost".into(),
            port: 8001,
            tracking_enabled: true,
            vts_object_global_max_items: Default::default(),
        }
    }
}