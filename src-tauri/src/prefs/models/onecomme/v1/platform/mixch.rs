use serde::{Deserialize, Serialize};

use super::CommandViewOptions;

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct MixchConfig {
    pub command_options: CommandOptions,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct CommandOptions {
    pub enter_message: EnterMessage,
    pub fan: Fan,
    pub share: Share,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct EnterMessage(pub CommandViewOptions);

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Fan(pub CommandViewOptions);

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Share(pub CommandViewOptions);
