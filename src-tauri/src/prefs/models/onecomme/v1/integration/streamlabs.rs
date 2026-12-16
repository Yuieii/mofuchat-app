use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::prefs::onecomme::platform::{CommandViewOptions, SystemMessageType};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct StreamlabsConfig {
    pub enabled: bool,
    pub command_options: HashMap<String, CommandViewOptions>,
}

impl Default for StreamlabsConfig {
    fn default() -> Self {
        let mut options = HashMap::new();

        options.insert("youtube.follow".into(), CommandViewOptions {
            enabled: true,
            speech: false,
            use_notification: Some(false),
            as_comment: Some(false),
            type_: Some(SystemMessageType::Info),
            ..Default::default()
        });
        
        options.insert("streamlabs.donation".into(), CommandViewOptions {
            enabled: true,
            speech: false,
            use_notification: Some(false),
            as_comment: Some(true),
            type_: Some(SystemMessageType::Info),
            ..Default::default()
        });

        Self {
            enabled: Default::default(),
            command_options: options,
        }
    }
}