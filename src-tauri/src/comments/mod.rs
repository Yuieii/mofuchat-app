#![allow(dead_code)]

pub mod twitch;
pub mod youtube;

use std::ops::{Deref, DerefMut};

use crate::comments::twitch::TwitchCommentData;
use crate::comments::youtube::YouTubeCommentData;
use crate::prefs::RgbColor;
use crate::services::twitch::hermes;
use serde::{Deserialize, Serialize};
use twitch_api::eventsub::channel::ChannelCustomPowerUpRedemptionAddV1Payload;
use twitch_api::helix::bits::CustomPowerUp;
use twitch_api::types::Image;
use twitch_api::{
    eventsub::channel::ChannelPointsCustomRewardRedemptionAddV1Payload, helix::points::CustomReward,
};

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
#[non_exhaustive]
pub enum CommentRenderer {
    #[serde(rename_all = "camelCase")]
    Text {
        content: String,
    },

    #[serde(rename_all = "camelCase")]
    System {
        content: String,
    },

    #[serde(rename_all = "camelCase")]
    Url {
        content: String,
    },

    #[serde(rename_all = "camelCase")]
    Emote {
        name: String,
        url: String,
    },

    #[serde(rename_all = "camelCase")]
    Mention {
        content: String,
    },

    #[serde(rename_all = "camelCase")]
    TwitchCheermote {
        name: String,
        url: String,
        bits: u32,
    },
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged, rename_all = "camelCase")]
pub enum SubscriptionTier {
    Number(u64),
    Text(String),
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", content = "url", rename_all = "camelCase")]
pub enum RedeemableImage {
    Colored(String),
    Monochrome(String),
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RedeemableUnit {
    ChannelPoints,
    CheerBits,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum NotificationRenderer {
    #[serde(rename_all = "camelCase")]
    Raid {
        amount: u64,
        #[serde(alias = "from_shared")]
        from_shared: bool,
    },

    #[serde(rename_all = "camelCase")]
    WatchStreak {
        amount: u64,
    },

    #[serde(rename_all = "camelCase")]
    PaidSubscription {
        tier: SubscriptionTier,
        cumulative: Option<u64>,
        streak: Option<u64>,
    },

    #[serde(rename_all = "camelCase")]
    CommunitySubGift {
        tier: SubscriptionTier,
        amount: u64,
    },

    #[serde(rename_all = "camelCase")]
    GiftSubscription {
        tier: SubscriptionTier,
        #[serde(alias = "recipient_name")]
        recipient_name: String,
    },

    #[serde(rename_all = "camelCase")]
    Redeemable {
        unit: RedeemableUnit,
        amount: u64,
        title: String,
        image: RedeemableImage,
        description: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CommentPlatform {
    Bilibili,
    Chzzk,
    Kick,
    Mirrativ,
    Niconama,
    Showroom,
    Snn,
    Streamlabs,
    System,
    Tiktok,
    Twicas,
    Twitch,
    Unknown,
    WhoWatch,
    YouTube,

    External,

    #[serde(untagged)]
    Other(String),
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserBadge {
    pub url: String,
    pub label: String,
}

/*
export interface BaseResponse {
    id: string;
    userId: string;
    liveId: string;
    name: string;
    screenName?: string;
    isOwner: boolean;
    isSupporter?: boolean;
    displayName?: string;
    nickname?: string;
    hasGift: boolean;
    autoModerated?: boolean;
    /**
     * 自動保留（autoModerated）されていたコメントが、その後モデレーター/配信者に
     * 承認されて表示に回ったことを示す。承認コメントは元の投稿時刻を保持するため、
     * 表示側で「保留から承認」を明示し、古い場合は読み上げを抑止する。
     */
    approvedAfterAutoModeration?: boolean;
    profileImage: string;
    originalProfileImage?: string;
    badges: BaseBadge[];
    timestamp: string;
    comment: string;
    speechText?: string;
    isFirstTime?: boolean;
    isRepeater?: boolean;
    commentVisible?: boolean;
    meta?: CommentMeta;
    /**
     * このコメントが運ぶユーザー属性（`name`/`profileImage`/`badges`）が部分的にしか
     * 信頼できないことを示す印。存在すること自体が印になる。
     *
     * ここに入っている項目（`name`/`profileImage`）だけが加工前の実値。入っていない
     * 項目と `badges` は表示用に加工された値やフォールバック値の可能性があるため、
     * 実際の視聴者情報として扱ってはならない。
     * このフィールド自体が無いコメントは、従来どおり全項目を実値として扱ってよい。
     */
    originalUser?: {
        name?: string;
        profileImage?: string;
    };
    /** コメントとして流れないイベントをコメント形式で扱うときに付与される。 */
    event?: CommentEvent;
}
*/

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommonCommentData {
    pub id: String,
    pub comment: String,
    pub user_id: String,
    pub timestamp: String,
    pub name: String,
    pub display_name: Option<String>,
    pub nickname: Option<String>,
    pub has_gift: bool,
    pub profile_image: Option<String>,
    pub badges: Vec<UserBadge>,
    pub notification_renderers: Vec<NotificationRenderer>,
    pub renderers: Vec<CommentRenderer>,
    pub reply_comment_id: Option<String>,
}

pub trait AsCommentData {
    fn as_data(&self) -> &CommonCommentData;
}

pub trait AsCommentDataMut {
    fn as_data_mut(&mut self) -> &mut CommonCommentData;
}

pub trait CommentDataBuilder: AsCommentDataMut + Sized {
    fn with_id(mut self, id: String) -> Self {
        self.as_data_mut().id = id;
        self
    }

    fn with_user_id(mut self, user_id: String) -> Self {
        self.as_data_mut().user_id = user_id;
        self
    }

    fn with_comment(mut self, comment: String) -> Self {
        self.as_data_mut().comment = comment;
        self
    }

    fn with_notification_renderers(mut self, renderers: Vec<NotificationRenderer>) -> Self {
        self.as_data_mut().notification_renderers = renderers;
        self
    }

    fn with_renderers(mut self, renderers: Vec<CommentRenderer>) -> Self {
        self.as_data_mut().renderers = renderers;
        self
    }

    fn with_prepended_renderer(mut self, renderer: CommentRenderer) -> Self {
        self.as_data_mut().renderers.insert(0, renderer);
        self
    }

    fn with_reply_comment_id(mut self, id: Option<String>) -> Self {
        self.as_data_mut().reply_comment_id = id;
        self
    }

    fn with_gift(mut self, has_gift: bool) -> Self {
        self.as_data_mut().has_gift = has_gift;
        self
    }
}

impl<T: AsCommentDataMut + Sized> CommentDataBuilder for T {}

impl CommonCommentData {
    pub fn generate_comment_from_renderer(&mut self) {
        let mut html = String::new();

        for renderer in self.renderers.clone() {
            match renderer {
                CommentRenderer::Text { content } => {
                    html.push_str(&content);
                }

                CommentRenderer::Url { content } => {
                    html.push_str(&format!("<a href=\"{content}\">{content}</a>"));
                }

                CommentRenderer::Emote { name, url } => {
                    html.push_str(&format!(
                        "<img class=\"emote\" src=\"{url}\" alt=\"{name}\" />"
                    ));
                }

                CommentRenderer::TwitchCheermote { name, url, bits } => {
                    html.push_str(&format!(
                        "<img class=\"emote\" src=\"{url}\" alt=\"{name}\" /> {bits}&nbsp;"
                    ));
                }

                CommentRenderer::Mention { content } => {
                    html.push_str(&format!("@{content}"));
                }

                CommentRenderer::System { content } => {
                    html.push_str(&content);
                }

                #[allow(unreachable_patterns)]
                _ => {}
            }
        }

        self.comment = html;
    }
}

impl Default for CommonCommentData {
    fn default() -> Self {
        CommonCommentData {
            id: "".into(),
            comment: "".into(),
            user_id: "".into(),
            timestamp: "".into(),
            name: "".into(),
            display_name: None,
            nickname: None,
            has_gift: false,
            profile_image: None,
            badges: vec![],
            notification_renderers: vec![],
            renderers: vec![],
            reply_comment_id: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "service", content = "data", rename_all = "lowercase")]
#[non_exhaustive]
pub enum CommentData {
    YouTube(YouTubeCommentData),
    Twitch(TwitchCommentData),
    External(ExternalCommentData),
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged, rename_all = "camelCase")]
pub enum Either<L, R> {
    Left(L),
    Right(R),
}

impl<T> Either<T, T> {
    fn select(self) -> T {
        match self {
            Either::Left(l) => l,
            Either::Right(r) => r,
        }
    }
}

impl<L, R> Either<L, R> {
    pub fn as_ref(&self) -> Either<&L, &R> {
        match self {
            Either::Left(l) => Either::Left(l),
            Either::Right(r) => Either::Right(r),
        }
    }

    pub fn as_mut_ref(&mut self) -> Either<&mut L, &mut R> {
        match self {
            Either::Left(l) => Either::Left(l),
            Either::Right(r) => Either::Right(r),
        }
    }

    pub fn left(&self) -> Option<&L> {
        match self {
            Either::Left(l) => Some(l),
            _ => None,
        }
    }

    pub fn left_mut(&mut self) -> Option<&mut L> {
        match self {
            Either::Left(l) => Some(l),
            _ => None,
        }
    }

    pub fn right(&self) -> Option<&R> {
        match self {
            Either::Right(r) => Some(r),
            _ => None,
        }
    }

    pub fn right_mut(&mut self) -> Option<&mut R> {
        match self {
            Either::Right(r) => Some(r),
            _ => None,
        }
    }

    pub fn map_left<Ret, F>(self, f: F) -> Either<Ret, R>
    where
        F: FnOnce(L) -> Ret,
    {
        match self {
            Either::Left(l) => Either::Left(f(l)),
            Either::Right(r) => Either::Right(r),
        }
    }

    pub fn map_right<Ret, F>(self, f: F) -> Either<L, Ret>
    where
        F: FnOnce(R) -> Ret,
    {
        match self {
            Either::Left(l) => Either::Left(l),
            Either::Right(r) => Either::Right(f(r)),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged, rename_all = "camelCase")]
pub enum RewardUnion {
    CustomReward(CustomReward),
    CustomPowerUp(CustomPowerUp),
    HermesReward(hermes::Reward),
}

impl RewardUnion {
    pub fn id(&self) -> String {
        match self {
            RewardUnion::CustomReward(reward) => reward.id.to_string(),
            RewardUnion::CustomPowerUp(reward) => reward.id.to_string(),
            RewardUnion::HermesReward(reward) => reward.id.to_string(),
        }
    }

    pub fn image(&self) -> &Option<Image> {
        match self {
            RewardUnion::CustomReward(reward) => &reward.image,
            RewardUnion::CustomPowerUp(reward) => &reward.image,
            RewardUnion::HermesReward(reward) => &reward.image,
        }
    }

    pub fn default_image(&self) -> &Option<Image> {
        match self {
            RewardUnion::CustomReward(reward) => &reward.default_image,
            RewardUnion::CustomPowerUp(reward) => &reward.default_image,
            RewardUnion::HermesReward(reward) => &reward.default_image,
        }
    }

    pub fn title(&self) -> &String {
        match self {
            RewardUnion::CustomReward(reward) => &reward.title,
            RewardUnion::CustomPowerUp(reward) => &reward.title,
            RewardUnion::HermesReward(reward) => &reward.title,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged, rename_all = "camelCase")]
pub enum RedemptionUnion {
    CustomReward(ChannelPointsCustomRewardRedemptionAddV1Payload),
    CustomPowerUp(ChannelCustomPowerUpRedemptionAddV1Payload),
    HermesReward(hermes::Redemption),
}

impl RedemptionUnion {
    pub fn user_input(&self) -> String {
        match self {
            RedemptionUnion::CustomReward(redemption) => redemption.user_input.clone(),
            RedemptionUnion::CustomPowerUp(redemption) => redemption.user_input.clone(),
            RedemptionUnion::HermesReward(redemption) => {
                redemption.user_input.clone().unwrap_or_default()
            }
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct ExternalCommentData {
    #[serde(flatten)]
    pub base: CommonCommentData,
}

impl CommentData {
    pub fn common_data(&self) -> &CommonCommentData {
        match self {
            CommentData::YouTube(data) => &data.base,
            CommentData::Twitch(data) => &data.base,
            CommentData::External(data) => &data.base,
        }
    }

    pub fn common_data_mut(&mut self) -> &mut CommonCommentData {
        match self {
            CommentData::YouTube(data) => &mut data.base,
            CommentData::Twitch(data) => &mut data.base,
            CommentData::External(data) => &mut data.base,
        }
    }

    pub fn into_common_data(self) -> CommonCommentData {
        match self {
            CommentData::YouTube(data) => data.base,
            CommentData::Twitch(data) => data.base,
            CommentData::External(data) => data.base,
        }
    }

    pub fn generate_comment_from_renderer(&mut self) {
        match self {
            CommentData::Twitch(data) => data.generate_comment_from_renderer(),
            _ => self.common_data_mut().generate_comment_from_renderer(),
        }
    }

    pub fn try_as_youtube(&self) -> Option<&YouTubeCommentData> {
        match self {
            CommentData::YouTube(data) => Some(data),
            _ => None,
        }
    }

    pub fn try_as_twitch(&self) -> Option<&TwitchCommentData> {
        match self {
            CommentData::Twitch(data) => Some(data),
            _ => None,
        }
    }

    pub fn try_into_twitch(self) -> std::result::Result<TwitchCommentData, CommentData> {
        match self {
            CommentData::Twitch(data) => Ok(data),
            _ => Err(self),
        }
    }

    pub fn unwrap_twitch(self) -> TwitchCommentData {
        match self {
            CommentData::Twitch(data) => data,
            _ => panic!("Called unwrap_twitch() on non CommentData::Twitch"),
        }
    }
}

impl Deref for CommentData {
    type Target = CommonCommentData;

    fn deref(&self) -> &Self::Target {
        self.common_data()
    }
}

impl DerefMut for CommentData {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.common_data_mut()
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    pub id: String,
    pub url: String,
    #[serde(flatten)]
    pub data: CommentData,
    pub color: RgbColor,
}
