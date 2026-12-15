use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct SpeechConfig {
    pub voice: String,
    pub volume: f32,
    pub rate: f32,
    pub pitch: f32,
    pub speech_format: String,
    pub exclude_user: String,

    pub comment_length_limit: bool,
    pub comment_length: usize,

    pub name_length_limit: bool,
    pub name_length: usize,
}

impl Default for SpeechConfig {
    fn default() -> Self {
        SpeechConfig {
            voice: String::default(),
            volume: 1.0,
            rate: 1.0,
            pitch: 1.0,
            speech_format: "{comment}".into(),
            exclude_user: "".into(),

            comment_length_limit: true,
            comment_length: 50,
            name_length_limit: false,
            name_length: 10,
        }
    }
}
