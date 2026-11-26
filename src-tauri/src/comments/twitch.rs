use serde::{Deserialize, Serialize};
use crate::comments::{CommonCommentData, RedemptionUnion, RewardUnion};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum MessageEffect {
    Simmer,
    RainbowEclipse,
    CosmicAbyss,
    Gigantified,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TwitchCommentData {
    #[serde(flatten)]
    pub base: CommonCommentData,
    /// Exists for compatibility with OneComme.
    pub origin: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bits: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward: Option<RewardUnion>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redemption: Option<RedemptionUnion>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect: Option<MessageEffect>,

    #[serde(skip)]
    pub partial_reward_id: Option<String>
}

impl TwitchCommentData {
    pub fn generate_comment_from_renderer(&mut self) {
        self.base.generate_comment_from_renderer();

        let data = &mut self.base.comment;

        if let (Some(redemption), Some(reward)) = (self.redemption.clone(), self.reward.clone()) {
            let image = reward.image().clone();
            let default_image = reward.default_image().clone();
            let title = reward.title().clone();

            let user_input = redemption.user_input().clone();

            if let Some(ref url) = image.or(default_image).map(|img| img.url_4x) {
                data.push_str(&format!("<img src=\"{url}\" />"));
            }
            data.push_str(&title);
            data.push_str("<br/>");
            data.push_str(&user_input);
        };
    }
}

impl Default for TwitchCommentData {
    fn default() -> Self {
        TwitchCommentData {
            origin: "".into(),
            base: Default::default(),
            bits: None,
            reward: None,
            redemption: None,
            effect: None,
            partial_reward_id: None,
        }
    }
}
