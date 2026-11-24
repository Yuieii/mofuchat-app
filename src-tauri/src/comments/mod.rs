use serde::{Deserialize, Serialize};
use twitch_api::{eventsub::channel::ChannelPointsCustomRewardRedemptionAddV1Payload, helix::points::CustomReward};
use twitch_api::eventsub::channel::ChannelCustomPowerUpRedemptionAddV1Payload;
use twitch_api::helix::bits::CustomPowerUp;
use crate::prefs::{RgbColor, Service};

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum CommentRenderer {
    Text {
        content: String,
    },
    Emote {
        name: String,
        url: String,
    },
    Mention {
        content: String,
    },
    TwitchCheermote {
        name: String,
        url: String,
        bits: u32,
    },
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CommentPlatform {
    Twitch,
    External,
    YouTube,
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
    pub display_name: String,
    pub nickname: Option<String>,
    pub has_gift: bool,
    pub profile_image: Option<String>,
    pub badges: Vec<UserBadge>,
    pub renderers: Vec<CommentRenderer>,
    pub reply_comment_id: Option<String>,
}

impl CommonCommentData {
    pub fn generate_comment_from_renderer(&mut self) {
        let mut html = String::new();

        for renderer in self.renderers.clone() {
            match renderer {
                CommentRenderer::Text { content } => {
                    html.push_str(&content);
                }

                CommentRenderer::Emote { name, url } => {
                    html.push_str(&format!("<img class=\"emote\" src=\"{url}\" alt=\"{name}\" />"));
                }

                CommentRenderer::Mention { content } => {
                    html.push_str(&format!("@{content}"));
                }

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
            display_name: "".into(),
            nickname: None,
            has_gift: false,
            profile_image: None,
            badges: vec![],
            renderers: vec![],
            reply_comment_id: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged, rename_all = "camelCase")]
#[non_exhaustive]
pub enum CommentData {
    Twitch(TwitchCommentData),
    External(ExternalCommentData),
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged, rename_all = "camelCase")]
#[non_exhaustive]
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
        F: FnOnce(L) -> Ret
    {
        match self {
            Either::Left(l) => Either::Left(f(l)),
            Either::Right(r) => Either::Right(r),
        }
    }

    pub fn map_right<Ret, F>(self, f: F) -> Either<L, Ret>
    where
        F: FnOnce(R) -> Ret
    {
        match self {
            Either::Left(l) => Either::Left(l),
            Either::Right(r) => Either::Right(f(r)),
        }
    }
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
    pub reward: Option<Either<CustomReward, CustomPowerUp>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redemption: Option<Either<
        ChannelPointsCustomRewardRedemptionAddV1Payload,
        ChannelCustomPowerUpRedemptionAddV1Payload
    >>,
}

impl TwitchCommentData {
    pub fn generate_comment_from_renderer(&mut self) {
        self.base.generate_comment_from_renderer();

        let data = &mut self.base.comment;
        
        if let (Some(redemption), Some(reward)) = (self.redemption.clone(), self.reward.clone()) {
            let image = reward.as_ref()
                .map_left(|r| r.image.clone())
                .map_right(|r| r.image.clone())
                .select();

            let default_image = reward.as_ref()
                .map_left(|r| r.default_image.clone())
                .map_right(|r| r.default_image.clone())
                .select();

            let title = reward.as_ref()
                .map_left(|r| r.title.clone())
                .map_right(|r| r.title.clone())
                .select();

            let user_input = redemption.as_ref()
                .map_left(|r| r.user_input.clone())
                .map_right(|r| r.user_input.clone())
                .select();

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
            CommentData::Twitch(data) => &data.base,
            CommentData::External(data) => &data.base,
        }
    }

    pub fn common_data_mut(&mut self) -> &mut CommonCommentData {
        match self {
            CommentData::Twitch(data) => &mut data.base,
            CommentData::External(data) => &mut data.base,
        }
    }

    pub fn into_common_data(self) -> CommonCommentData {
        match self {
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
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    pub id: String,
    pub url: String,
    pub service: CommentPlatform,
    pub data: CommentData,
    pub color: RgbColor,
}