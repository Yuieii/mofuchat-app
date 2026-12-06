use serde::{Deserialize, Serialize};

use super::CommandViewOptions;

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct NicoNamaConfig {
    pub show_184: bool,
    pub show_line_break_comment: bool,
    pub output_line_break_comment: bool,
    pub speech_line_break_comment: bool,
    pub anonymous_name: String,
    pub command_options: CommandOptions,
}

impl Default for NicoNamaConfig {
    fn default() -> Self {
        Self {
            show_184: true,
            show_line_break_comment: true,
            output_line_break_comment: false,
            speech_line_break_comment: false,
            anonymous_name: "".into(),
            command_options: Default::default(),
        }
    }
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct CommandOptions {
    pub nicoad: Nicoad,
    pub quote: Quote,
    pub cruise: Cruise,
    pub emotion: Emotion,
    pub ichiba: Ichiba,
    pub program_extended: ProgramExtended,
    pub ranking_in: RankingIn,
    pub ranking_updated: RankingUpdated,
    pub visited: Visited,
    pub disconnect: Disconnect,
    pub survey: Survey,
    pub before_end: BeforeEnd,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Nicoad(pub CommandViewOptions);

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Quote(pub CommandViewOptions);

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Cruise(pub CommandViewOptions);

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Emotion(pub CommandViewOptions);

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Ichiba(pub CommandViewOptions);

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct ProgramExtended(pub CommandViewOptions);

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct RankingIn(pub CommandViewOptions);

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct RankingUpdated(pub CommandViewOptions);


#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Visited(pub CommandViewOptions);

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Disconnect(pub CommandViewOptions);

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Survey(pub CommandViewOptions);

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct BeforeEnd(pub CommandViewOptions);