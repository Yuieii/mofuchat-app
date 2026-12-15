use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct AppConfig {
    pub lang: Language,
    pub test_comments: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            lang: Default::default(),
            test_comments: concat!(
                "88888\nすごい\nいいね\n初見です\nこんにちはー！\ngg\nnf\n頑張れ！！\nナイスー！\nないすー\nおめでとう!!!\n",
                "かっこいい！\nお疲れ様でした\nうんうん\nそうだよねー\nわかるわー\nノノノノ\nすごい！！！\nwwwwwwww\nww\n草w"
            ).into()
        }
    }
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
pub enum Language {
    #[default]
    #[serde(rename = "en")]
    English,

    #[serde(rename = "zh_CN")]
    SimplifiedChinese,

    #[serde(rename = "zh_TW")]
    TraditionalChinese,

    #[serde(rename = "ja_JP")]
    Japanese,

    #[serde(rename = "th_TH")]
    Thai,

    #[serde(untagged)]
    Other(String),
}
