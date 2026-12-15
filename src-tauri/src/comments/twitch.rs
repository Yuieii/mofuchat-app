use crate::comments::{
    AsCommentDataMut, CommentData, CommonCommentData, RedemptionUnion, RewardUnion,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum MessageEffect {
    Simmer,
    RainbowEclipse,
    CosmicAbyss,
    Gigantified,
}

/*
    /** Shared Chat（一緒にストリーム）中の投稿元チャンネル情報 */
    interface SourceRoom {
        id: string;
        login: string;
        name: string;
        profileImage: string;
        isOwn: boolean;
    }
    interface CommentResponse extends BaseResponse {
        bits?: string;
        price?: number;
        unit?: string;
        paidText?: string;
        colors?: Colors;
        turbo?: string;
        flags?: string;
        animationId?: string;
        mod?: string;
        subscriber?: '0' | '1';
        isModerator: boolean;
        reward?: Twitch.Reward;
        isChannelPoint?: boolean;
        screenName: string;
        /**
         * ギフト（メンバーシップ/サブスクギフト）の受取人一覧。
         *
         * mass gift（`submysterygift`）に紐づく `subgift` は、送信元コメント
         * （`submysterygift` 側の CommentResponse）の `giftReceivers` へ受取人を
         * 積んでいく。単発 subgift（対応する `submysterygift` の無い `subgift`、
         * `subgiftStandalone`）は自分自身の `giftReceivers` に受取人 1 件を持つ。
         *
         * コメントの `userId`/`screenName`/`name` は常に送信者（贈った人）を指す
         * （本文＝ローカライズ文言が送信者主体のため）。受取人の
         * userId は本文からは復元できないため、この配列が唯一の構造化された
         * 参照先になる。
         */
        giftReceivers?: SponsorshipGiftReceivers[];
        /**
         * mass subgift（サブギフトの一括贈呈、`submysterygift`）で贈られた個数。
         * IRC の `msg-param-mass-gift-count` タグ由来。値が取得できない場合は
         * 付与しない（`undefined`）。ギフト記録の個数計上に使う。
         */
        giftCount?: number;
        /**
         * サブスク種別（`sub`/`resub`/`subgift`/`submysterygift`/
         * `giftpaidupgrade`/`anongiftpaidupgrade`）。
         * ギフト記録で種別ごとに集計・区別するために使う。
         */
        subType?: string;
        /**
         * サブスクの Tier（1/2/3）。IRC の `msg-param-sub-plan` タグ由来。
         * Tier ごとに金額が異なるため、蓄積後に区別できるよう転記する。
         */
        tier?: number;
        /** サブスクの plan 名。IRC の `msg-param-sub-plan-name` タグ由来。 */
        plan?: string;
        sourceRoom?: Twitch.SourceRoom;
        /**
         * ギフト記録の安定 ID（EventSub の redemption id、または IRC 単独フォールバック
         * 時の合成 ID `tw-powerup-${IRC message id}`）。
         *
         * `comment.data.id` は生成経路ごとに体系が異なり、redemption ID を
         * そのまま復元できない。ギフト記録を一意に定めるために安定 ID
         * 自体をこのフィールドで持ち回す。
         * 表示・読み上げ・WordParty は参照しないため挙動に影響しない。
         */
        rewardRedemptionId?: string;
        /**
         * 真のイベント時刻（EventSub の `Redemption.redeemed_at`、または IRC 単独
         * フォールバック時の `tmi-sent-ts`。いずれも ISO 8601）。
         *
         * 表示用の `comment.data.timestamp` は経路の都合で処理時刻になることがあり
         * （再接続時のバックログ等で真の交換時刻とずれる）、ギフト記録に使う真の
         * 発生時刻を別途運ぶための記録専用フィールド。表示・読み上げ・WordParty は
         * 参照しない（表示される timestamp 自体は変更しない）。
         */
        redeemedAt?: string;
        /**
         * カスタムパワーアップの引き換え status（EventSub の `event.status`）。
         * 記録専用で、表示・読み上げ・WordParty は参照しない。
         */
        redemptionStatus?: string;
        origin?: string;
    }
*/

#[derive(Debug, Clone)]
pub enum SubscriberState {
    NotSubscribed,
    Subscribed,
}

impl Serialize for SubscriberState {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            SubscriberState::NotSubscribed => serializer.serialize_str("0"),
            SubscriberState::Subscribed => serializer.serialize_str("1"),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceRoom {
    pub id: String,
    pub login: String,
    pub name: String,
    pub profile_image: Option<String>,
    pub is_own: bool,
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
    pub subscriber: Option<SubscriberState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bits: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward: Option<RewardUnion>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redemption: Option<RedemptionUnion>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect: Option<MessageEffect>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_room: Option<SourceRoom>,

    // -- Implementation detail
    #[serde(skip)]
    pub(crate) partial_reward_id: Option<String>,
}

impl AsCommentDataMut for TwitchCommentData {
    fn as_data_mut(&mut self) -> &mut CommonCommentData {
        &mut self.base
    }
}

impl TwitchCommentData {
    pub fn generate_comment_from_renderer(&mut self) {
        self.base.generate_comment_from_renderer();

        let data = &mut self.base.comment;

        if let Some(reward) = self.reward.clone() {
            let original = data.clone();

            data.clear();

            let image = reward.image().clone();
            let default_image = reward.default_image().clone();
            let title = reward.title().clone();

            if let Some(ref url) = image.or(default_image).map(|img| img.url_4x) {
                data.push_str(&format!("<img src=\"{url}\" />"));
            }

            data.push_str(&title);
            data.push_str("<br/>");
            data.push_str(&original);
        };
    }

    pub fn with_effect(mut self, effect: Option<MessageEffect>) -> Self {
        self.effect = effect;
        self
    }

    pub fn with_source_room(mut self, source_room: Option<SourceRoom>) -> Self {
        self.source_room = source_room;
        self
    }

    pub fn with_bits(mut self, bits: Option<usize>) -> Self {
        self.bits = bits;
        self
    }

    pub fn with_partial_reward_id(mut self, id: Option<String>) -> Self {
        self.partial_reward_id = id;
        self
    }

    /*
        base: CommonCommentData {
            reply_comment_id: payload
                .reply
                .map(|r| format!("tw-{}", r.parent_message_id.to_string())),
            has_gift: bits.is_some(),
            ..Default::default()
        },
        bits,
        effect,
        partial_reward_id: payload
            .channel_points_custom_reward_id
            .clone()
            .map(|r| r.to_string()),
        ..Default::default()
    */

    pub fn into_data(self) -> CommentData {
        CommentData::Twitch(self)
    }
}

impl Default for TwitchCommentData {
    fn default() -> Self {
        TwitchCommentData {
            origin: "".into(),
            base: Default::default(),
            bits: None,
            subscriber: None,
            reward: None,
            redemption: None,
            effect: None,
            source_room: None,

            partial_reward_id: None,
        }
    }
}
