pub mod hermes;

use async_trait::async_trait;
use chrono::{TimeDelta, Utc};
use futures_util::{SinkExt, StreamExt, TryStreamExt, future};
use keyring::Entry;
use serde::{Deserialize, Serialize};
use std::pin::Pin;
use std::sync::Weak;
use std::task::{Context, Poll};
use std::{collections::HashMap, sync::Arc, time::Duration};
use tauri::AppHandle;
use tauri::async_runtime::JoinHandle;
use tokio::sync::{Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};
use url::Url;

use twitch_api::common::chat::{Fragment, Message};
use twitch_api::eventsub::channel::chat::message::{Badge, MessageType, Reply};
use twitch_api::eventsub::channel::chat::notification::{self, Notification};
use twitch_api::eventsub::channel::custom_power_up_redemption::{
    ChannelCustomPowerUpRedemptionAddV1, ChannelCustomPowerUpRedemptionAddV1Payload,
};
use twitch_api::eventsub::channel::*;
use twitch_api::eventsub::stream::{StreamOfflineV1, StreamOfflineV1Payload, StreamOnlineV1};
use twitch_api::eventsub::*;
use twitch_api::extra;
use twitch_api::helix::Scope;
use twitch_api::helix::chat::{BadgeSet, GetChannelChatBadgesRequest, GetGlobalChatBadgesRequest};
use twitch_api::helix::streams::Stream;
use twitch_api::helix::subscriptions::BroadcasterSubscription;
use twitch_api::twitch_oauth2::id::DeviceCodeResponse;
use twitch_api::twitch_oauth2::tokens::errors::RetrieveTokenError;
use twitch_api::types::{EmoteUrlBuilder, EventSubId, UserId};
use twitch_api::{HelixClient, eventsub, types};

use twitch_api::{
    twitch_oauth2::{
        AccessToken, ClientId, DeviceUserTokenBuilder, RefreshToken, TwitchToken, UserToken,
        client::Client,
    },
    types::Nickname,
};

use crate::cached::{Ttl, TtlMap};
use crate::comments::twitch::{MessageEffect, SourceRoom, SubscriberState};
use crate::comments::{
    CommentDataBuilder, NotificationRenderer, RedeemableImage, RedeemableUnit, SubscriptionTier,
};
use crate::comments::{
    CommentPlatform, CommonCommentData, RedemptionUnion, RewardUnion, UserBadge,
    twitch::TwitchCommentData,
};
use crate::prefs::Service;
use crate::services::AppEvent;
use crate::services::twitch::hermes::{DropGuard, HermesClient};
use crate::{
    comments::{Comment, CommentData, CommentRenderer},
    services::{ServiceEvent, adapter::ServiceAdapter},
    state::ManagerExt,
};
use eyre::Result;
use futures_util::future::join_all;
use reqwest_websocket::Upgrade;
use thiserror::Error;
use tokio::time::Instant;
use twitch_api::helix::channels::ChannelInformation;
use twitch_api::helix::eventsub::CreateEventSubSubscription;
use twitch_api::helix::users::{GetUsersRequest, User};

const CLIENT_ID: &str = env!("TWITCH_CLIENT_ID");

struct ForceSendFuture<F: Future>(F);

impl<F: Future> ForceSendFuture<F> {
    fn new(f: F) -> Self {
        Self(f)
    }
}

impl<F: Future> Future for ForceSendFuture<F> {
    type Output = F::Output;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let inner = unsafe { self.map_unchecked_mut(|s| &mut s.0) };
        inner.poll(cx)
    }
}

unsafe impl<F: Future> Send for ForceSendFuture<F> {}

#[derive(Error, Clone, Debug)]
enum TwitchError {
    #[error("Pending device code flow authentication")]
    PendingDeviceCodeFlow,

    #[error("Internal error: {0}")]
    InternalError(String),

    #[error("General error: {0}")]
    General(String),
    // #[error("Need authentication")]
    // NeedAuth,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserTokenModel {
    pub access_token: String,
    pub refresh_token: String,
}

impl UserTokenModel {
    pub fn new(source: &UserToken) -> Self {
        Self {
            access_token: source.access_token.secret().into(),
            refresh_token: source
                .refresh_token
                .as_ref()
                .expect("No refresh token available")
                .secret()
                .into(),
        }
    }

    async fn try_into_token<C: Client>(self, client: &C) -> Result<UserToken> {
        let token = UserToken::from_existing_or_refresh_token(
            client,
            AccessToken::new(self.access_token),
            RefreshToken::new(self.refresh_token),
            ClientId::new(CLIENT_ID.into()),
            None,
        )
        .await;

        let token = match token {
            Ok(token) => Ok(token),
            Err(err) => {
                match &err {
                    RetrieveTokenError::ValidationError { .. } => {
                        log::error!("Could not validate the token! {:?}", err);
                    }
                    RetrieveTokenError::RefreshTokenError { .. } => {
                        log::error!("Could not refresh the token! {:?}", err);
                    }
                    _ => {}
                }
                Err(err)
            }
        }?;

        Ok(token)
    }
}

fn build_renderers<'a>(
    message: &'a Message,
    reply: impl Into<Option<&'a Reply>>,
) -> Vec<CommentRenderer> {
    let reply = reply.into();
    message.fragments
        .iter()
        .enumerate()
        .filter_map(|(i, fragment)| {
            if reply.is_some() && i == 0 && match fragment {
                Fragment::Mention { .. } => true,
                _ => false
            } {
                None
            } else {
                Some(fragment)
            }
        })
        .map(|fragment| match fragment {
            Fragment::Text { text } => {
                let mut renderers = vec![];
                let mut start = 0;
                let re = regex::regex!(r"https?:\/\/[-_.!~*\'()a-zA-Z0-9;\/?:\@&=+\$,%#\u3000-\u30FE\u4E00-\u9FA0\uFF01-\uFFE3]+");
                for m in re.find_iter(text) {
                    let m_start = m.start();
                    let m_end = m.end();

                    if m_start - start > 0 {
                        renderers.push(CommentRenderer::Text { 
                            content: text[start..m_start].into() 
                        });
                    }

                    renderers.push(CommentRenderer::Url {
                        content: text[m_start..m_end].into()
                    });

                    start = m_end;
                }

                if text.len() - start > 0 {
                    renderers.push(CommentRenderer::Text { 
                        content: text[start..].into() 
                    });
                }

                renderers
            }
            Fragment::Emote { text, emote } => vec![CommentRenderer::Emote {
                name: text.into(),
                url: EmoteUrlBuilder::new(&emote.id)
                    .animation_default()
                    .size_3x()
                    .render(),
            }],
            Fragment::Mention { text, .. } => vec![CommentRenderer::Mention {
                content: text[1..].into(),
            }],
            Fragment::Cheermote { cheermote, .. } => vec![CommentRenderer::TwitchCheermote {
                name: cheermote.prefix.clone(),
                url: format!(
                    "https://d3aqoihi2n8ty8.cloudfront.net/actions/{}/dark/animated/{}/4.gif",
                    cheermote.prefix, cheermote.tier
                ),
                bits: cheermote.bits as u32,
            }],
            _ => vec![CommentRenderer::Text {
                content: "?".into(),
            }]
        })
        .flatten()
        .collect()
}

async fn get_badges_from_recent_comments(
    app: &AppHandle,
    service_id: &str,
    user_id: &UserId,
) -> Vec<UserBadge> {
    let comments = app.lock_comments().await;
    comments
        .iter()
        .rev()
        .filter(|c| c.id == service_id)
        .map(|c| c.data.common_data())
        .find(|c| c.user_id == format!("tw-{}", user_id.clone()))
        .map(|c| c.badges.clone())
        .unwrap_or_default()
}

fn extract_login(url: &str) -> Option<String> {
    let url = Url::parse(url).ok()?;

    if url.scheme() != "https" {
        return None;
    }

    if url.host_str() != Some("twitch.tv") && url.host_str() != Some("www.twitch.tv") {
        return None;
    }

    url.path_segments()
        .map(|c| c.collect::<Vec<_>>().first().cloned())
        .flatten()
        .map(|s| s.to_string())
}

type SplitSink =
    futures_util::stream::SplitSink<reqwest_websocket::WebSocket, reqwest_websocket::Message>;
type SplitStream = futures_util::stream::SplitStream<reqwest_websocket::WebSocket>;

#[derive(Debug, Clone)]
pub struct CommentState<'a> {
    subscription: Option<&'a BroadcasterSubscription>,
    message_type: Option<String>,
}

impl Default for CommentState<'_> {
    fn default() -> Self {
        CommentState {
            subscription: None,
            message_type: None,
        }
    }
}

pub trait MessagePayload {
    fn badges(&self) -> Vec<Badge>;
    fn message(&self) -> Message;
    fn message_id(&self) -> types::MsgId;
    fn chatter_user_id(&self) -> types::UserId;
    fn chatter_user_login(&self) -> types::Nickname;
    fn broadcaster_user_id(&self) -> types::UserId;
    fn broadcaster_user_login(&self) -> types::Nickname;
    fn source_broadcaster_user_id(&self) -> Option<types::UserId>;
    fn source_broadcaster_user_login(&self) -> Option<types::Nickname>;
    fn reply(&self) -> Option<Reply>;

    fn build_fake_irc(&self, handler: &TwitchServiceHandler, state: CommentState<'_>) -> String;
}

impl MessagePayload for ChannelChatMessageV1Payload {
    fn badges(&self) -> Vec<Badge> {
        self.badges.clone()
    }

    fn message(&self) -> Message {
        self.message.clone()
    }

    fn message_id(&self) -> types::MsgId {
        self.message_id.clone()
    }

    fn chatter_user_id(&self) -> types::UserId {
        self.chatter_user_id.clone()
    }

    fn chatter_user_login(&self) -> types::Nickname {
        self.chatter_user_login.clone()
    }

    fn broadcaster_user_id(&self) -> types::UserId {
        self.broadcaster_user_id.clone()
    }

    fn broadcaster_user_login(&self) -> types::Nickname {
        self.broadcaster_user_login.clone()
    }

    fn source_broadcaster_user_id(&self) -> Option<types::UserId> {
        self.source_broadcaster_user_id.clone()
    }

    fn source_broadcaster_user_login(&self) -> Option<types::Nickname> {
        self.source_broadcaster_user_login.clone()
    }

    fn reply(&self) -> Option<Reply> {
        self.reply.clone()
    }

    fn build_fake_irc(&self, handler: &TwitchServiceHandler, state: CommentState<'_>) -> String {
        handler.build_fake_irc(self.clone(), state)
    }
}

impl MessagePayload for ChannelChatNotificationV1Payload {
    fn badges(&self) -> Vec<Badge> {
        self.badges
            .iter()
            .map(|b| {
                let b = serde_json::to_string(b).unwrap();
                serde_json::from_str(&b).unwrap()
            })
            .collect()
    }

    fn message(&self) -> Message {
        self.message.clone()
    }

    fn message_id(&self) -> types::MsgId {
        self.message_id.clone()
    }

    fn chatter_user_id(&self) -> types::UserId {
        match &self.chatter {
            notification::Chatter::Chatter {
                chatter_user_id, ..
            } => chatter_user_id.clone(),
            _ => "274598607".into(),
        }
    }

    fn chatter_user_login(&self) -> types::Nickname {
        match &self.chatter {
            notification::Chatter::Chatter {
                chatter_user_login, ..
            } => chatter_user_login.clone(),
            _ => "ananonymousgifter".into(),
        }
    }

    fn broadcaster_user_id(&self) -> types::UserId {
        self.broadcaster_user_id.clone()
    }

    fn broadcaster_user_login(&self) -> types::Nickname {
        self.broadcaster_user_login.clone()
    }

    fn source_broadcaster_user_id(&self) -> Option<types::UserId> {
        self.source_broadcaster_user_id.clone()
    }

    fn source_broadcaster_user_login(&self) -> Option<types::Nickname> {
        self.source_broadcaster_user_login.clone()
    }

    fn reply(&self) -> Option<Reply> {
        None
    }

    fn build_fake_irc(&self, handler: &TwitchServiceHandler, state: CommentState<'_>) -> String {
        handler.build_fake_irc_sys(self.clone(), state)
    }
}

#[cfg(not(dev))]
#[inline]
async fn benchmark<F: Future>(_: &str, run: F) -> F::Output {
    return run.await;
}

#[cfg(dev)]
async fn benchmark<F: Future>(tag: &str, run: F) -> F::Output {
    let start = Instant::now();
    let result = run.await;
    let delta = Instant::now() - start;
    log::debug!("Benchmark: \"{tag}\" took {delta:?}");
    result
}

// MARK: - TwitchServiceHandler

pub struct TwitchServiceHandler {
    app: AppHandle,
    service_id: String,
    user_id: RwLock<String>,
    user_subscriptions: Mutex<TtlMap<UserId, BroadcasterSubscription>>,
    channel_badges: Mutex<Option<Ttl<Vec<BadgeSet>>>>,
    subscribe_entry: Mutex<()>,
    subscriptions: Mutex<Vec<EventSubId>>,
    failed_subscriptions: Mutex<Vec<String>>,
    last_reward_comment: Mutex<Option<Comment>>,
    weak_adapter: Weak<TwitchServiceAdapter>,
    weak_self: Weak<Self>,
}

// MARK: Struct management

impl TwitchServiceHandler {
    pub fn new_shared(
        app: AppHandle,
        id: String,
        weak_adapter: &Weak<TwitchServiceAdapter>,
    ) -> Arc<Self> {
        Arc::new_cyclic(move |weak| Self {
            app,
            service_id: id,
            user_id: RwLock::new("".into()),
            user_subscriptions: Mutex::new(TtlMap::new()),
            channel_badges: Mutex::new(None),
            subscribe_entry: Mutex::new(()),
            subscriptions: Mutex::new(vec![]),
            failed_subscriptions: Mutex::new(vec![]),
            last_reward_comment: Mutex::new(None),
            weak_adapter: weak_adapter.clone(),
            weak_self: Weak::clone(weak),
        })
    }

    pub async fn set_user_id(&self, user_id: String) {
        let mut lock = self.user_id.write().await;
        *lock = user_id;
    }

    pub async fn user_id(&self) -> String {
        let lock = self.user_id.read().await;
        lock.clone()
    }

    pub fn shared(&self) -> Arc<Self> {
        self.weak_self
            .upgrade()
            .expect("Should be able to upgrade from weak self")
    }

    pub fn adapter(&self) -> Arc<TwitchServiceAdapter> {
        self.weak_adapter
            .upgrade()
            .expect("Should be able to upgrade adapter")
    }

    async fn lock_write_subscriptions(&self) -> MutexGuard<'_, Vec<EventSubId>> {
        self.subscriptions.lock().await
    }

    async fn lock_write_failed_subscriptions(&self) -> MutexGuard<'_, Vec<String>> {
        self.failed_subscriptions.lock().await
    }

    pub async fn accepts_subscription(&self, id: EventSubId) -> bool {
        self.subscriptions.lock().await.contains(&id)
    }
}

impl TwitchServiceHandler {
    async fn wait_get_renderers_from_last_redemption(
        &self,
        user_id: String,
        reward_id: String,
    ) -> Vec<CommentRenderer> {
        loop {
            let mut reward_comment = self.last_reward_comment.lock().await;

            let renderers = reward_comment
                .iter()
                .map(|c| c.data.clone().unwrap_twitch())
                .filter(|data| {
                    data.clone().base.user_id == user_id.clone()
                        && data
                            .clone()
                            .partial_reward_id
                            .map(|r| r == reward_id.clone())
                            .unwrap_or(false)
                })
                .map(|c| c.base.renderers.clone())
                .last();

            if let Some(renderers) = renderers {
                *reward_comment = None;
                return renderers;
            }

            drop(reward_comment);
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }
}

// MARK: Subscription lifecycle

impl TwitchServiceHandler {
    pub async fn resubscribe(&self) -> Result<()> {
        log::debug!("Resubscribing for service {}", self.service_id);

        let mut subs = self.lock_write_failed_subscriptions().await;
        subs.clear();
        drop(subs);

        let mut subs = self.lock_write_subscriptions().await;
        subs.clear();
        drop(subs);

        self.subscribe().await
    }

    pub async fn subscribe(&self) -> Result<()> {
        let client = self.adapter();
        client.ensure_websocket().await;

        let _lock = self.subscribe_entry.lock().await;
        let id = self.service_id.clone();

        let subs = self.subscriptions.lock().await;
        if !subs.is_empty() {
            log::debug!(
                "Not creating EventSub subscriptions for service {id:?} because we already have them"
            );
            return Ok(());
        }
        drop(subs);

        log::debug!("Creating EventSub subscriptions for service {id:?}");

        let token = match self.adapter().authenticate().await {
            Ok(token) => token,
            Err(err) => return Err(err.into()),
        };

        log::trace!("User ID: {:?}", self.user_id);

        log::trace!("Waiting for WebSocket session ID to be available...");
        loop {
            let adapter = self.adapter();
            let session = adapter.lock_read_websocket_session().await;
            let is_none = session.is_none();
            drop(session);

            if !is_none {
                break;
            }

            tokio::time::sleep(Duration::from_millis(100)).await;
        }

        log::trace!("Sending requests for creating subscriptions...");

        let user_id = self.user_id().await;

        let _ = tokio::join!(
            self.create_subscription(
                ChannelChatMessageV1::new(user_id.clone(), token.user_id.clone()),
                &token
            ),
            self.create_subscription(
                ChannelChatNotificationV1::new(user_id.clone(), token.user_id.clone()),
                &token
            ),
            self.create_subscription(
                ChannelChatClearV1::new(user_id.clone(), token.user_id.clone()),
                &token
            ),
            self.create_subscription(
                ChannelChatMessageDeleteV1::new(user_id.clone(), token.user_id.clone()),
                &token
            ),
            self.create_subscription(StreamOnlineV1::broadcaster_user_id(user_id.clone()), &token),
            self.create_subscription(
                StreamOfflineV1::broadcaster_user_id(user_id.clone()),
                &token
            ),
            // self.create_subscription(
            //     ChannelUpdateV2::broadcaster_user_id(user_id.clone()),
            //     &token),
        );

        let (success, ..) = tokio::join!(
            self.create_subscription(
                ChannelPointsCustomRewardRedemptionAddV1::broadcaster_user_id(user_id.clone()),
                &token
            ),
            self.create_subscription(
                ChannelCustomPowerUpRedemptionAddV1::broadcaster_user_id(user_id.clone()),
                &token
            )
        );

        if !success {
            log::debug!(
                "Failed to create redemption subscriptions, user_id={:?}",
                user_id
            );
            log::debug!("Use fallback Hermes client...");

            self.adapter().start_hermes_gateway(id.clone()).await?;
        } else {
            log::debug!(
                "Successfully created redemption subscriptions, user_id={:?}",
                user_id
            );
        }

        self.app.service_tx().send(ServiceEvent::ServiceConnected {
            id: self.service_id.clone(),
        })?;

        let shared = self.shared();
        tauri::async_runtime::spawn(async move {
            let _ = shared.adapter().update_stream_info().await;
        });

        Ok(())
    }

    pub async fn unsubscribe(&self) -> Result<()> {
        let mut subs = self.lock_write_failed_subscriptions().await;
        subs.clear();
        drop(subs);

        let mut subs = self.lock_write_subscriptions().await;
        let token = self.adapter().authenticate().await?;

        for sub_id in &*subs {
            self.adapter()
                .client
                .delete_eventsub_subscription(sub_id, &token)
                .await?;
        }

        let _ = self
            .app
            .service_tx()
            .send(ServiceEvent::ServiceDeactivated {
                id: self.service_id.clone(),
            });

        subs.clear();
        Ok(())
    }
}

// MARK: Building fake IRC

impl TwitchServiceHandler {
    fn build_fake_irc_common_pre<'a>(
        &self,
        payload: &impl MessagePayload,
        state: CommentState<'a>,
    ) -> String {
        // @badge-info=subscriber/30;badges=broadcaster/1,subscriber/3000,ditto/1;client-nonce=93f3a69797af4fe9a99beb27ac191086;color=#FF69B4;display-name=宵野悠依;emote-only=1;emotes=emotesv2_ad65b41241374ae9b1aff02978062b7f:0-14/emotesv2_0a10a776e05749c78374b0faa075c4d2:16-29;first-msg=0;flags=;id=dbe3c8e9-0cd6-4560-bf84-f563ece2e827;mod=0;returning-chatter=0;room-id=1034516996;subscriber=1;tmi-sent-ts=1795637598014;turbo=0;user-id=1034516996;user-type= :yuieii_!yuieii_@yuieii_.tmi.twitch.tv PRIVMSG #yuieii_ :yuieiiDinoDance yuieiiWaveHand
        let mut emote_map: HashMap<String, Vec<(usize, usize)>> = HashMap::new();
        let mut index = 0usize;

        for fragment in &payload.message().fragments {
            match fragment {
                Fragment::Emote { emote, .. } => {
                    let emote_id = emote.id.to_string();
                    emote_map
                        .entry(emote_id)
                        .and_modify(|e| e.push((index, index + fragment.text().chars().count())))
                        .or_insert(vec![(index, index + fragment.text().chars().count())]);
                }
                _ => {}
            }

            index += fragment.text().chars().count();
        }

        let mut irc = "@mofu-fake-irc=1;".to_string();
        irc.push_str("emotes=");

        let mut add_slash = false;
        for (emote, positions) in &emote_map {
            if add_slash {
                irc.push('/');
            }
            add_slash = true;

            irc.push_str(&emote);
            irc.push(':');

            let mut add_comma = false;
            for (from, to) in positions {
                if add_comma {
                    irc.push(',');
                }
                add_comma = true;

                irc.push_str(&format!("{}-{}", from, to));
            }
        }

        irc.push(';');

        if let Some(_) = state.subscription {
            irc.push_str("subscriber=1;");
        }

        irc
    }

    fn build_fake_irc_common_post<'a>(
        &self,
        mut irc: String,
        payload: &impl MessagePayload,
        state: CommentState<'a>,
    ) -> String {
        irc.push_str(&format!("id={};", payload.message_id().to_string()));
        irc.push_str(&format!(
            "user-id={}",
            payload.chatter_user_id().to_string()
        ));

        // This is the separator indicating the end of the tags
        irc.push_str(" :");

        let message_type = state.message_type;

        let user_name = payload.chatter_user_login().to_string();
        irc.push_str(&format!(
            "{}!{}@{}.tmi.twitch.tv",
            &user_name, &user_name, &user_name
        ));
        irc.push_str(&format!(
            " {} #{} :",
            message_type.unwrap_or("PRIVMSG".into()),
            payload.broadcaster_user_login().to_string()
        ));
        irc.push_str(&payload.message().text.clone());

        irc
    }

    fn build_fake_irc_sys<'a>(
        &self,
        payload: ChannelChatNotificationV1Payload,
        mut state: CommentState<'a>,
    ) -> String {
        let mut irc = self.build_fake_irc_common_pre(&payload, state.clone());

        match &payload.notification {
            Notification::WatchStreak(streak) => {
                irc.push_str("msg-id=viewermilestone;");
                irc.push_str("msg-param-category=watch-streak;");
                irc.push_str(&format!("msg-param-value={};", streak.streak_count));
            }

            Notification::Raid(raid) => {
                // TODO: Investigate the real msg-id here
                // For now let's just use raid because our code knows it when it starts with "raid"
                irc.push_str("msg-id=raid;");
                irc.push_str(&format!("msg-param-viewerCount={};", raid.viewer_count));
            }

            Notification::SharedChatRaid(raid) => {
                // TODO: Investigate the real msg-id here
                // For now let's just use raid because our code knows it when it starts with "raid"
                irc.push_str("source-msg-id=raid;");
                irc.push_str("msg-id=sharedchatnotice;");
                irc.push_str(&format!("msg-param-viewerCount={};", raid.viewer_count));
            }

            Notification::CommunitySubGift(sub) => {
                // TODO: Investigate the msg-id here
                let tier = match &sub.sub_tier {
                    types::SubscriptionTier::Tier1 => "1000".to_string(),
                    types::SubscriptionTier::Tier2 => "2000".into(),
                    types::SubscriptionTier::Tier3 => "3000".into(),
                    types::SubscriptionTier::Prime => "Prime".into(),
                    types::SubscriptionTier::Other(tier) => tier.clone(),
                };

                irc.push_str(&format!("msg-param-sub-plan={};", tier));
            }

            Notification::Subscription(sub) => {
                // TODO: Investigate the msg-id here
                let tier = match &sub.sub_tier {
                    types::SubscriptionTier::Tier1 => "1000".to_string(),
                    types::SubscriptionTier::Tier2 => "2000".into(),
                    types::SubscriptionTier::Tier3 => "3000".into(),
                    types::SubscriptionTier::Prime => "Prime".into(),
                    types::SubscriptionTier::Other(tier) => tier.clone(),
                };

                irc.push_str(&format!("msg-param-sub-plan={};", tier));
            }

            Notification::Resubscription(resub) => {
                // TODO: Investigate the msg-id here
                let tier = match &resub.sub_tier {
                    types::SubscriptionTier::Tier1 => "1000".to_string(),
                    types::SubscriptionTier::Tier2 => "2000".into(),
                    types::SubscriptionTier::Tier3 => "3000".into(),
                    types::SubscriptionTier::Prime => "Prime".into(),
                    types::SubscriptionTier::Other(tier) => tier.clone(),
                };

                irc.push_str(&format!("msg-param-sub-plan={};", tier));
                irc.push_str(&format!(
                    "msg-param-cumulative-months={};",
                    resub.cumulative_months
                ));

                if let Some(months) = resub.streak_months {
                    irc.push_str("msg-param-should-streak-months=1;");
                    irc.push_str(&format!("msg-param-streak-months={};", months));
                } else {
                    irc.push_str("msg-param-should-streak-months=0;");
                }
            }

            Notification::Announcement(announcement) => {
                let color = match &announcement.color {
                    extra::AnnouncementColor::Blue => "BLUE".to_string(),
                    extra::AnnouncementColor::Green => "GREEN".to_string(),
                    extra::AnnouncementColor::Orange => "ORANGE".to_string(),
                    extra::AnnouncementColor::Purple => "PURPLE".to_string(),
                    _ => "PRIMARY".to_string(),
                };

                irc.push_str(&format!("msg-param-color={};", color));
                state = CommentState {
                    subscription: state.subscription,
                    message_type: Some("USERNOTICE".into()),
                };
            }

            Notification::SharedChatAnnouncement(announcement) => {
                let color = match &announcement.color {
                    extra::AnnouncementColor::Blue => "BLUE".to_string(),
                    extra::AnnouncementColor::Green => "GREEN".to_string(),
                    extra::AnnouncementColor::Orange => "ORANGE".to_string(),
                    extra::AnnouncementColor::Purple => "PURPLE".to_string(),
                    _ => "PRIMARY".to_string(),
                };

                irc.push_str(&format!("msg-param-color={};", color));
                state = CommentState {
                    subscription: state.subscription,
                    message_type: Some("USERNOTICE".into()),
                };
            }

            _ => {}
        }

        self.build_fake_irc_common_post(irc, &payload, state)
    }

    fn build_fake_irc<'a>(
        &self,
        payload: ChannelChatMessageV1Payload,
        state: CommentState<'a>,
    ) -> String {
        let mut irc = self.build_fake_irc_common_pre(&payload, state.clone());

        // If this is a reply, add related information
        if let Some(reply) = &payload.reply {
            irc.push_str(&format!(
                "reply-parent-msg-id={};",
                reply.parent_message_id.to_string()
            ));
        }

        match payload.message_type {
            MessageType::PowerUpsGigantifiedEmote => {
                irc.push_str(&format!("msg-id={};", "gigantified-emote".to_string()));
            }

            MessageType::PowerUpsMessageEffect => {
                irc.push_str(&format!("msg-id={};", "animated-message".to_string()));
            }

            _ => {}
        }

        if let Some(animation) = &payload.channel_points_animation_id {
            irc.push_str(&format!("animation-id={};", animation));
        }

        self.build_fake_irc_common_post(irc, &payload, state)
    }
}

// MARK: Subscriptions

impl TwitchServiceHandler {
    async fn create_subscription<E: EventSubscription + Send>(
        &self,
        subscription: E,
        token: &UserToken,
    ) -> bool {
        match self
            .adapter()
            .create_subscription_inner(subscription, token)
            .await
        {
            Ok(sub) => {
                let mut subs = self.lock_write_subscriptions().await;
                let sub_id = sub.id.clone();
                log::debug!("Subscribed {:?}, id={:?}", sub.type_, sub_id);
                subs.push(sub_id.clone());
                true
            }

            Err(err) => {
                let mut failed_subs = self.lock_write_failed_subscriptions().await;
                let event_type = E::EVENT_TYPE.to_string();
                log::error!("Failed to subscribe {:?}, err={:?}", event_type, err);
                failed_subs.push(event_type);
                false
            }
        }
    }

    pub async fn get_user_subscription(
        &self,
        token: &UserToken,
        user_id: &str,
    ) -> Option<BroadcasterSubscription> {
        let mut lock = self.user_subscriptions.lock().await;
        let id = UserId::new(user_id.into());
        if let Some(subscription) = lock.get_cloned(&id).await {
            return Some(subscription);
        }

        let subscription = self
            .adapter()
            .client
            .get_broadcaster_subscriptions(token)
            .try_filter(|s| future::ready(s.user_id.as_str() == user_id))
            .into_inner()
            .next()
            .await
            .transpose()
            .ok()?;

        if let Some(subscription) = &subscription {
            lock.set(id, subscription.clone(), TimeDelta::minutes(5))
                .await;
        }

        subscription
    }

    async fn push_comment(&self, comment: Comment) -> Result<()> {
        let prefs = self.app.lock_prefs().await;
        let config = prefs.config.config.clone();
        drop(prefs);

        let data = comment
            .data
            .try_as_twitch()
            .expect("Twitch handler can only produce Twitch comments");

        if let Some(source_room) = &data.source_room {
            let allow_foreign = config.platform.twitch.shared_chat_get_foreign_comment;
            if !allow_foreign && !source_room.is_own {
                return Ok(());
            }
        }

        if let Some(_reward) = &data.reward {
            let get_channel_points = config.platform.twitch.get_channel_point_message;
            if !get_channel_points {
                return Ok(());
            }
        }

        self.app.push_comment(comment.clone()).await?;

        if let Some(source_room) = &data.source_room {
            if !source_room.is_own && !config.platform.twitch.shared_chat_export_foreign_comment {
                return Ok(());
            }
        }

        if let Some(_reward) = &data.reward {
            let export_channel_points = config.platform.twitch.export_channel_point_message;
            if !export_channel_points {
                return Ok(());
            }
        }

        self.app.export_comment(comment).await?;
        Ok(())
    }
}

// MARK: Process received events.

impl TwitchServiceHandler {
    async fn process_payload(&self, event: Event) -> Result<()> {
        match event {
            Event::ChannelChatMessageV1(Payload { message, .. }) => match message {
                eventsub::Message::Notification(payload) => {
                    self.process_comment(payload).await?;
                }
                _ => {}
            },

            Event::ChannelChatClearV1(Payload { message, .. }) => match message {
                eventsub::Message::Notification(payload) => {
                    self.process_clear(payload).await?;
                }
                _ => {}
            },

            Event::ChannelChatMessageDeleteV1(Payload { message, .. }) => match message {
                eventsub::Message::Notification(payload) => self.process_delete(payload).await?,
                _ => {}
            },

            Event::StreamOnlineV1(Payload { message, .. }) => match message {
                eventsub::Message::Notification(..) => {
                    self.adapter().update_stream_info().await?;
                }
                _ => {}
            },

            Event::StreamOfflineV1(Payload { message, .. }) => match message {
                eventsub::Message::Notification(payload) => {
                    self.process_stream_offline(payload).await?;
                }
                _ => {}
            },

            Event::ChannelPointsCustomRewardRedemptionAddV1(Payload { message, .. }) => {
                match message {
                    eventsub::Message::Notification(payload) => {
                        self.process_redemption(payload).await?;
                    }
                    _ => {}
                }
            }

            Event::ChannelCustomPowerUpRedemptionAddV1(Payload { message, .. }) => match message {
                eventsub::Message::Notification(payload) => {
                    self.process_power_up(payload).await?;
                }
                _ => {}
            },

            Event::ChannelChatNotificationV1(Payload { message, .. }) => match message {
                eventsub::Message::Notification(payload) => {
                    self.process_sys_message(payload).await?;
                }
                _ => {}
            },

            _ => {
                log::debug!("Event not handled: {event:?}")
            }
        }
        Ok(())
    }

    async fn process_clear(&self, _payload: ChannelChatClearV1Payload) -> Result<()> {
        let app = &self.app;
        app.clear_comments().await?;
        Ok(())
    }

    async fn process_delete(&self, payload: ChannelChatMessageDeleteV1Payload) -> Result<()> {
        let app = &self.app;
        app.delete_comment(format!("tw-{}", payload.message_id.to_string()))
            .await?;
        Ok(())
    }

    async fn get_channel_badges(&self, token: &UserToken) -> Result<Vec<BadgeSet>> {
        let mut lock = self.channel_badges.lock().await;

        if let Some(badges) = &*lock {
            if let Some(badges) = badges.cached() {
                return Ok(badges.clone());
            }
        }

        let adapter = self.adapter();
        let badges = adapter
            .client
            .req_get(
                GetChannelChatBadgesRequest::broadcaster_id(self.user_id().await),
                token,
            )
            .await?
            .data;

        if let Some(lock) = &mut *lock {
            lock.replace(badges.clone());
        } else {
            *lock = Some(Ttl::new(badges.clone(), TimeDelta::hours(6)));
        }
        Ok(badges)
    }

    async fn process_common_message<T: MessagePayload>(
        &self,
        payload: T,
        token: &UserToken,
    ) -> Result<TwitchCommentData> {
        let timestamp = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
        let start_time = Instant::now();
        let adapter = self.adapter();

        let chatter_user_id = payload.chatter_user_id();

        let (chatter, global_badges, channel_badges, subscription, source_room) = tokio::join!(
            benchmark(
                "Get user from ID",
                adapter.get_user_from_id(&chatter_user_id, token)
            ),
            benchmark("Get global badges", adapter.get_global_badges(token)),
            benchmark("Get channel badges", self.get_channel_badges(token)),
            benchmark(
                "Get user subscription",
                self.get_user_subscription(token, chatter_user_id.as_str())
            ),
            benchmark(
                "Get source room",
                self.get_source_room_from_option_id(token, payload.source_broadcaster_user_id())
            )
        );

        let delta_time = Instant::now() - start_time;
        log::debug!("Fetching comment info took {:?}", delta_time);

        let chatter = chatter?;

        let mut should_invalidate = false;
        let mut invalidate_count = 0;

        let mut global_badges = global_badges?;
        let mut channel_badges = channel_badges?;

        let badges = loop {
            if should_invalidate {
                global_badges = adapter.get_global_badges(token).await?;
                channel_badges = self.get_channel_badges(token).await?;
            }

            let badges = payload
                .badges()
                .iter()
                .map(|badge| {
                    channel_badges
                        .iter()
                        .find(|b| b.set_id == badge.set_id)
                        .or_else(|| global_badges.iter().find(|b| b.set_id == badge.set_id))
                        .map(|b| b.versions.iter().find(|v| v.id == badge.id))
                        .flatten()
                        .map(|b| (b.title.clone(), b.image_url_4x.clone()))
                        .map(|(title, url)| UserBadge { url, label: title })
                        .unwrap_or_else(|| {
                            should_invalidate = true;
                            UserBadge {
                                url: "".into(),
                                label: "Unknown".into(),
                            }
                        })
                })
                .collect();

            if should_invalidate && invalidate_count < 3 {
                if let Some(cache) = &mut *self.channel_badges.lock().await {
                    cache.invalidate();
                }

                if let Some(cache) = &mut *adapter.global_badges.lock().await {
                    cache.invalidate();
                }

                invalidate_count += 1
            } else {
                break badges;
            }
        };

        log::trace!("--- Transforming fragments into renderer");

        let reply = payload.reply();
        let renderers = build_renderers(&payload.message(), reply.as_ref());

        let irc = payload.build_fake_irc(
            &self,
            CommentState {
                subscription: subscription.as_ref(),
                message_type: None,
            },
        );

        Ok(TwitchCommentData {
            base: CommonCommentData {
                id: format!("tw-{}", payload.message_id().as_str()),
                user_id: format!("tw-{}", chatter.id.to_string()),
                timestamp,
                name: chatter.login.to_string(),
                display_name: Some(chatter.display_name.to_string()),
                nickname: None,
                profile_image: chatter.profile_image_url,
                badges,
                renderers,
                ..Default::default()
            },
            origin: irc,
            source_room,
            subscriber: subscription.map(|_| SubscriberState::Subscribed),
            ..Default::default()
        })
    }

    pub async fn process_sys_message(
        &self,
        payload: ChannelChatNotificationV1Payload,
    ) -> Result<()> {
        let app = &self.app;

        log::debug!("--- Start processing system message");

        let id = self.service_id.clone();
        let adapter = self.adapter();
        let token = adapter.authenticate().await?;

        let service = app
            .lock_prefs()
            .await
            .get_service_by_id(&id)
            .unwrap()
            .clone();

        log::trace!("--- Getting chatter info: needs avatar");

        let builder = self.process_common_message(payload.clone(), &token).await?;

        let mut notification_renderers = vec![];

        fn sub_tier_convert(tier: types::SubscriptionTier) -> SubscriptionTier {
            match tier {
                types::SubscriptionTier::Tier1 => SubscriptionTier::Number(1),
                types::SubscriptionTier::Tier2 => SubscriptionTier::Number(2),
                types::SubscriptionTier::Tier3 => SubscriptionTier::Number(3),
                types::SubscriptionTier::Prime => SubscriptionTier::Text("Prime".into()),
                types::SubscriptionTier::Other(str) => SubscriptionTier::Text(str),
            }
        }

        match &payload.notification {
            Notification::Subscription(sub) => {
                let mut lock = self.user_subscriptions.lock().await;
                lock.invalidate(&payload.chatter_user_id()).await;

                notification_renderers.push(NotificationRenderer::PaidSubscription {
                    tier: sub_tier_convert(sub.sub_tier.clone()),
                    cumulative: None,
                    streak: None,
                })
            }

            Notification::Resubscription(sub) => {
                let mut lock = self.user_subscriptions.lock().await;
                lock.invalidate(&payload.chatter_user_id()).await;

                notification_renderers.push(NotificationRenderer::PaidSubscription {
                    tier: sub_tier_convert(sub.sub_tier.clone()),
                    cumulative: Some(sub.cumulative_months as u64),
                    streak: sub.streak_months.map(|s| s as u64),
                })
            }

            Notification::CommunitySubGift(gift) => {
                notification_renderers.push(NotificationRenderer::CommunitySubGift {
                    tier: sub_tier_convert(gift.sub_tier.clone()),
                    amount: gift.total as u64,
                })
            }

            Notification::SubGift(gift) => {
                let mut lock = self.user_subscriptions.lock().await;
                lock.invalidate(&gift.recipient_user_id).await;

                notification_renderers.push(NotificationRenderer::GiftSubscription {
                    tier: sub_tier_convert(gift.sub_tier.clone()),
                    recipient_name: gift.recipient_user_name.to_string(),
                })
            }

            Notification::WatchStreak(streak) => {
                notification_renderers.push(NotificationRenderer::WatchStreak {
                    amount: streak.streak_count as u64,
                })
            }

            Notification::Raid(raid) => notification_renderers.push(NotificationRenderer::Raid {
                amount: raid.viewer_count as u64,
                from_shared: false,
            }),

            Notification::SharedChatSub(sub) => {
                notification_renderers.push(NotificationRenderer::PaidSubscription {
                    tier: sub_tier_convert(sub.sub_tier.clone()),
                    cumulative: None,
                    streak: None,
                })
            }

            Notification::SharedChatResub(sub) => {
                notification_renderers.push(NotificationRenderer::PaidSubscription {
                    tier: sub_tier_convert(sub.sub_tier.clone()),
                    cumulative: Some(sub.cumulative_months as u64),
                    streak: sub.streak_months.map(|s| s as u64),
                })
            }

            Notification::SharedChatRaid(raid) => {
                notification_renderers.push(NotificationRenderer::Raid {
                    amount: raid.viewer_count as u64,
                    from_shared: true,
                })
            }

            Notification::SharedChatCommunitySubGift(gift) => {
                notification_renderers.push(NotificationRenderer::CommunitySubGift {
                    tier: sub_tier_convert(gift.sub_tier.clone()),
                    amount: gift.total as u64,
                })
            }

            Notification::SharedChatSubGift(gift) => {
                notification_renderers.push(NotificationRenderer::GiftSubscription {
                    tier: sub_tier_convert(gift.sub_tier.clone()),
                    recipient_name: gift.recipient_user_name.to_string(),
                })
            }

            _ => {}
        }

        let builder = builder
            .with_prepended_renderer(CommentRenderer::System {
                content: payload.system_message.clone(),
            })
            .with_notification_renderers(notification_renderers);

        let comment = Comment {
            id: service.id.clone(),
            url: service.url.clone(),
            color: service.color.clone(),
            data: builder.into_data(),
        };

        log::debug!("--- Pushing comment event...");
        self.push_comment(comment).await?;

        Ok(())
    }

    async fn get_source_room_from_option_id(
        &self,
        token: &UserToken,
        id: Option<UserId>,
    ) -> Option<SourceRoom> {
        let Some(id) = id else {
            return None;
        };

        let adapter = self.adapter();
        let user = adapter.get_user_from_id(&id, token).await;

        let Ok(user) = user else {
            return None;
        };

        Some(SourceRoom {
            id: user.id.to_string(),
            login: user.login.to_string(),
            name: user.display_name.to_string(),
            profile_image: user.profile_image_url.clone(),
            is_own: user.id.to_string() == self.user_id().await,
        })
    }

    pub async fn process_comment(&self, payload: ChannelChatMessageV1Payload) -> Result<()> {
        let app = &self.app;

        let id = self.service_id.clone();
        let adapter = self.adapter();
        let token = adapter.authenticate().await?;

        let builder = self.process_common_message(payload.clone(), &token).await?;

        let service = app
            .lock_prefs()
            .await
            .get_service_by_id(&id)
            .unwrap()
            .clone();

        let effect = match payload.message_type {
            MessageType::PowerUpsGigantifiedEmote => Some(MessageEffect::Gigantified),
            MessageType::PowerUpsMessageEffect => {
                if let Some(animation) = payload.channel_points_animation_id {
                    if let Ok(animation) =
                        serde_json::from_value(serde_json::Value::String(animation))
                    {
                        Some(animation)
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            _ => None,
        };

        let bits = payload.cheer.map(|c| c.bits);

        let builder = builder
            .with_reply_comment_id(
                payload
                    .reply
                    .map(|r| format!("tw-{}", r.parent_message_id.to_string())),
            )
            .with_gift(bits.is_some())
            .with_effect(effect)
            .with_bits(bits)
            .with_partial_reward_id(
                payload
                    .channel_points_custom_reward_id
                    .clone()
                    .map(|r| r.to_string()),
            );

        let comment = Comment {
            id: service.id.clone(),
            url: service.url.clone(),
            color: service.color.clone(),
            data: builder.into_data(),
        };

        match payload.channel_points_custom_reward_id {
            Some(_) => {
                log::debug!("--- Storing reward comment...");
                let mut lock = self.last_reward_comment.lock().await;
                lock.replace(comment);
            }

            None => {
                log::debug!("--- Pushing comment event...");
                self.push_comment(comment).await?;
            }
        }

        Ok(())
    }

    async fn process_stream_offline(&self, _payload: StreamOfflineV1Payload) -> Result<()> {
        self.app.event_tx().send(AppEvent::StreamInfoInvalidate {
            service: self.service_id.clone(),
        })?;

        Ok(())
    }

    async fn process_redemption(
        &self,
        payload: ChannelPointsCustomRewardRedemptionAddV1Payload,
    ) -> Result<()> {
        let timestamp = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
        log::trace!("--- Start processing redemption");
        let token = self.adapter().authenticate().await?;

        let payload_clone = payload.clone();

        log::trace!("--- Getting chatter info: needs avatar");

        let chatter = self
            .adapter()
            .get_user_from_id(&payload.user_id, &token)
            .await?;

        let service = self
            .app
            .lock_prefs()
            .await
            .get_service_by_id(&self.service_id)
            .unwrap()
            .clone();

        log::trace!("--- Getting badge from previous comments");

        let comments = self.app.lock_comments().await;
        let badges = comments
            .iter()
            .rev()
            .filter(|c| c.id == self.service_id.clone())
            .map(|c| c.data.common_data())
            .find(|c| c.user_id == format!("tw-{}", payload.user_id.clone()))
            .map(|c| c.badges.clone())
            .unwrap_or_default();
        drop(comments);

        let renderers = if payload.user_input.trim().is_empty() {
            vec![]
        } else {
            self.wait_get_renderers_from_last_redemption(
                format!("tw-{}", payload.user_id.to_string()),
                payload.reward.id.to_string(),
            )
            .await
        };

        log::trace!("--- Getting reward detail");

        let reward = self
            .adapter()
            .client
            .get_custom_rewards(
                payload.broadcaster_user_id,
                false,
                &[payload.reward.id.as_str()][..].into(),
                &token,
            )
            .await?
            .first()
            .expect("Custom reward should exist")
            .clone();

        let notification = NotificationRenderer::Redeemable {
            unit: RedeemableUnit::ChannelPoints,
            amount: reward.cost as u64,
            title: reward.title.clone(),
            image: reward
                .image
                .as_ref()
                .map(|i| RedeemableImage::Colored(i.url_4x.clone()))
                .or_else(|| {
                    reward
                        .default_image
                        .as_ref()
                        .map(|i| RedeemableImage::Monochrome(i.url_4x.clone()))
                })
                .unwrap(),
            description: if !reward.prompt.clone().trim().is_empty() {
                Some(reward.prompt.clone())
            } else {
                None
            },
        };

        let notification_renderers = vec![notification];

        log::trace!("--- Pushing redemption as comment event...");

        self.push_comment(Comment {
            id: service.id.clone(),
            url: service.url.clone(),
            color: service.color.clone(),
            data: CommentData::Twitch(TwitchCommentData {
                base: CommonCommentData {
                    id: format!("tw-{}", payload.id.as_str()),
                    user_id: format!("tw-{}", payload.user_id.as_str()),
                    timestamp,
                    name: payload.user_login.into(),
                    display_name: Some(payload.user_name.into()),
                    profile_image: chatter.profile_image_url,
                    badges,
                    notification_renderers,
                    renderers,
                    ..Default::default()
                },
                origin: serde_json::to_string(&payload_clone)?,
                reward: Some(RewardUnion::CustomReward(reward)),
                redemption: Some(RedemptionUnion::CustomReward(payload_clone)),
                ..Default::default()
            }),
        })
        .await?;

        // app.service_tx().send(ServiceEvent::TwitchRedemptionCreated {
        //     service: id,
        //     redemption: payload
        // })?;
        Ok(())
    }

    async fn process_power_up(
        &self,
        payload: ChannelCustomPowerUpRedemptionAddV1Payload,
    ) -> Result<()> {
        let timestamp = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
        log::trace!("--- Start processing power up");
        let token = self.adapter().authenticate().await?;

        let payload_clone = payload.clone();

        log::trace!("--- Getting chatter info: needs avatar");

        let chatter = self
            .adapter()
            .get_user_from_id(&payload.user_id, &token)
            .await?;

        let service = self
            .app
            .lock_prefs()
            .await
            .get_service_by_id(&self.service_id)
            .unwrap()
            .clone();

        log::trace!("--- Getting badge from previous comments");

        let badges =
            get_badges_from_recent_comments(&self.app, &self.service_id, &payload.user_id).await;

        let renderers = if payload.user_input.trim().is_empty() {
            vec![]
        } else {
            self.wait_get_renderers_from_last_redemption(
                format!("tw-{}", payload.user_id.to_string()),
                payload.custom_power_up.id.to_string(),
            )
            .await
        };

        log::trace!("--- Getting reward detail");

        let reward = self
            .adapter()
            .client
            .get_custom_power_ups(
                payload.broadcaster_user_id,
                &[payload.custom_power_up.id.as_str()][..].into(),
                &token,
            )
            .await?
            .first()
            .expect("Custom reward should exist")
            .clone();

        let notification = NotificationRenderer::Redeemable {
            unit: RedeemableUnit::CheerBits,
            amount: reward.bits as u64,
            title: reward.title.clone(),
            image: reward
                .image
                .as_ref()
                .map(|i| RedeemableImage::Colored(i.url_4x.clone()))
                .or_else(|| {
                    reward
                        .default_image
                        .as_ref()
                        .map(|i| RedeemableImage::Monochrome(i.url_4x.clone()))
                })
                .unwrap(),
            description: if !reward.prompt.clone().trim().is_empty() {
                Some(reward.prompt.clone())
            } else {
                None
            },
        };

        let notification_renderers = vec![notification];

        log::trace!("--- Pushing redemption as comment event...");

        self.push_comment(Comment {
            id: service.id.clone(),
            url: service.url.clone(),
            color: service.color.clone(),
            data: CommentData::Twitch(TwitchCommentData {
                base: CommonCommentData {
                    id: format!("tw-{}", payload.id.as_str()),
                    user_id: format!("tw-{}", payload.user_id.as_str()),
                    timestamp,
                    name: payload.user_login.into(),
                    display_name: Some(payload.user_name.into()),
                    has_gift: true,
                    profile_image: chatter.profile_image_url,
                    badges,
                    notification_renderers,
                    renderers,
                    ..Default::default()
                },
                origin: serde_json::to_string(&payload_clone)?,
                bits: Some(payload.custom_power_up.bits as usize),
                reward: Some(RewardUnion::CustomPowerUp(reward)),
                redemption: Some(RedemptionUnion::CustomPowerUp(payload_clone)),
                ..Default::default()
            }),
        })
        .await?;

        // app.service_tx().send(ServiceEvent::TwitchRedemptionCreated {
        //     service: id,
        //     redemption: payload
        // })?;
        Ok(())
    }
}

// MARK: - TwitchServiceAdapter

pub struct TwitchServiceAdapter {
    app: AppHandle,
    client: HelixClient<'static, reqwest::Client>,
    http: reqwest::Client,
    users_cache: Mutex<TtlMap<UserId, User>>,
    handlers: RwLock<Vec<Arc<TwitchServiceHandler>>>,
    authenticate_lock: Mutex<Option<UserToken>>,
    websocket_lock: Mutex<()>,
    websocket_session: Arc<RwLock<Option<String>>>,
    websocket_tx: RwLock<Option<Arc<Mutex<SplitSink>>>>,
    global_badges: Mutex<Option<Ttl<Vec<BadgeSet>>>>,
    pending_auth: Mutex<Option<DeviceCodeResponse>>,
    loop_handle: Mutex<Option<JoinHandle<()>>>,
    hermes_handle: Mutex<Option<Arc<HermesClient>>>,
    last_validated_token: Mutex<Instant>,
    weak_self: Weak<Self>,
}

impl TwitchServiceAdapter {
    pub fn new_shared(app: AppHandle) -> Arc<Self> {
        Arc::new_cyclic(move |weak| Self {
            app,
            client: HelixClient::default(),
            http: reqwest::Client::builder()
                .http1_only()
                .build()
                .expect("Failed to create HTTP client"),
            users_cache: Mutex::new(TtlMap::new()),
            handlers: RwLock::new(vec![]),
            authenticate_lock: Mutex::new(None),
            websocket_lock: Mutex::new(()),
            websocket_session: Arc::new(RwLock::new(None)),
            websocket_tx: RwLock::new(None),
            global_badges: Mutex::new(None),
            pending_auth: Mutex::new(None),
            loop_handle: Mutex::new(None),
            hermes_handle: Mutex::new(None),
            last_validated_token: Mutex::new(Instant::now() - Duration::from_hours(1)),

            weak_self: weak.clone(),
        })
    }

    fn shared(&self) -> Arc<Self> {
        self.weak_self
            .upgrade()
            .expect("Should be able to upgrade from weak self")
    }

    async fn lock_read_websocket_session(&self) -> RwLockReadGuard<'_, Option<String>> {
        self.websocket_session.read().await
    }

    async fn lock_write_websocket_session(&self) -> RwLockWriteGuard<'_, Option<String>> {
        self.websocket_session.write().await
    }

    async fn get_user_from_id(
        &self,
        id: impl Into<&types::UserIdRef> + Send,
        token: &UserToken,
    ) -> Result<User> {
        let mut lock = self.users_cache.lock().await;
        let id = id.into().to_owned();
        if let Some(user) = lock.get_cloned(&id).await {
            return Ok(user);
        }

        let user = self.client.get_user_from_id(&id, token).await?.unwrap();

        lock.set(id, user.clone(), TimeDelta::hours(1)).await;
        Ok(user)
    }

    /// Get Twitch global badges via Helix.
    async fn get_global_badges(&self, token: &UserToken) -> Result<Vec<BadgeSet>> {
        let mut lock = self.global_badges.lock().await;

        if let Some(badges) = &*lock {
            if let Some(badges) = badges.cached() {
                return Ok(badges.clone());
            }
        }

        let badges = self
            .client
            .req_get(GetGlobalChatBadgesRequest::new(), token)
            .await?
            .data;

        if let Some(lock) = &mut *lock {
            lock.replace(badges.clone());
        } else {
            *lock = Some(Ttl::new(badges.clone(), TimeDelta::hours(24)));
        }
        Ok(badges)
    }

    async fn get_handler(&self, service_id: String) -> Option<Arc<TwitchServiceHandler>> {
        let handlers = self.handlers.read().await;
        handlers
            .iter()
            .find(|h| h.service_id == service_id)
            .map(|h| h.clone())
    }

    async fn ensure_handler(&self, service_id: String) -> Result<Arc<TwitchServiceHandler>> {
        if let Some(handler) = self.get_handler(service_id.clone()).await {
            return Ok(handler);
        }

        let mut handlers = self.handlers.write().await;

        let handler =
            TwitchServiceHandler::new_shared(self.app.clone(), service_id.clone(), &self.weak_self);

        handlers.push(handler.clone());
        drop(handlers);

        let token = self.authenticate().await?;

        // At this point we should check if we can create this handler again

        let prefs = self.app.lock_prefs().await;
        let service = prefs.get_service_by_id(&service_id).unwrap().clone();
        drop(prefs);

        if !service.enabled {
            return Err(TwitchError::InternalError("Service is not enabled".into()).into());
        }

        let login = extract_login(&service.url).unwrap();

        let user = self
            .client
            .get_user_from_login(&Nickname::new(login), &token)
            .await?
            .unwrap();

        handler.set_user_id(user.id.to_string()).await;
        Ok(handler)
    }

    async fn update_stream_info(&self) -> Result<()> {
        let handlers = self.handlers.read().await;
        let keys: Vec<_> = handlers.iter().map(|h| h.user_id()).collect();
        let keys = join_all(keys).await;
        drop(handlers);

        let token = self.authenticate().await?;

        let stream_ids = keys.clone();
        let streams: Vec<Stream> = self
            .client
            .get_streams_from_ids(&stream_ids[..].into(), &token)
            .try_collect()
            .await?;

        let channel_ids = keys.clone();
        let channels: Vec<ChannelInformation> = self
            .client
            .get_channels_from_ids(&channel_ids[..].into(), &token)
            .try_collect()
            .await?;

        let user = self
            .client
            .req_get(GetUsersRequest::new(), &token)
            .await?
            .data
            .first()
            .expect("Self user must be available")
            .clone();

        for channel in &channels {
            let user_id = channel.broadcaster_id.to_string();
            let stream = streams.iter().find(|s| s.user_id.as_str() == user_id);

            let id = self.query_service_by_user_id(user_id.as_str()).await?;
            let followers = self
                .client
                .get_total_channel_followers(user_id, &token)
                .await?;

            self.app.event_tx().send(AppEvent::StreamInfoUpdate {
                service: id,
                title: channel.title.clone(),
                logged_in_as: Some(user.display_name.to_string()),
                live_since: stream.map(|s| s.started_at.to_string()),
                viewer_count: stream.map(|s| s.viewer_count),
                followers: Some(followers as usize),
                on_air: stream.is_some(),
            })?;
        }

        Ok(())
    }

    async fn query_service_by_user_id(&self, user_id: &str) -> Result<String> {
        let handlers = self.handlers.read().await;

        for handler in handlers.iter() {
            if handler.user_id().await.as_str() == user_id {
                return Ok(handler.service_id.clone());
            }
        }

        Err(TwitchError::General(format!("Service with user ID {user_id} not found")).into())
    }

    async fn dispatch_payload(&self, event: Event) -> Result<()> {
        let sub_id = event.subscription()?.id.clone();
        let handlers = self.handlers.read().await;
        for handler in &*handlers {
            if handler.accepts_subscription(sub_id.clone()).await {
                let handler = handler.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = handler.process_payload(event).await;
                });
                return Ok(());
            }
        }

        log::warn!("No handlers can accept this payload. sub_id={:?}", sub_id);
        Ok(())
    }

    async fn process_ws_event(&self, frame: &str) -> Result<()> {
        match Event::parse_websocket(frame)? {
            EventsubWebsocketData::Welcome { payload, .. } => {
                let mut session_id = self.lock_write_websocket_session().await;
                session_id.replace(payload.session.id.into_owned());
                drop(session_id);
            }
            EventsubWebsocketData::Reconnect { .. } => {
                // TODO: Handle reconnect
            }
            EventsubWebsocketData::Notification { payload, .. } => {
                self.dispatch_payload(payload).await?;
            }
            _ => {}
        }

        Ok(())
    }

    async fn process_ws_message(&self, message: reqwest_websocket::Message) -> Result<()> {
        match message {
            reqwest_websocket::Message::Text(text) => {
                self.process_ws_event(&text).await?;
            }

            reqwest_websocket::Message::Ping(bytes) => {
                let tx = self.ensure_websocket().await;
                let mut tx = tx.lock().await;
                tx.send(reqwest_websocket::Message::Pong(bytes)).await?;
                let _ = self.update_stream_info().await;
            }

            reqwest_websocket::Message::Close { code, reason } => {
                log::warn!("Connection closed!!! code={code:?} reason={reason:?}");
            }

            _ => {}
        }

        Ok(())
    }

    async fn resubscribe_all(&self) {
        let handlers = self.handlers.read().await;
        let cloned = handlers.clone();
        drop(handlers);

        log::debug!("Resubscribing for all handlers...");
        for handler in cloned {
            let _ = handler.resubscribe().await;
        }
    }

    pub async fn ensure_websocket(&self) -> Arc<Mutex<SplitSink>> {
        let _lock = self.websocket_lock.lock().await;

        let mut websocket_tx = self.websocket_tx.write().await;
        if websocket_tx.is_some() {
            return websocket_tx.as_ref().unwrap().clone();
        }

        const EVENTSUB_SERVER_HOST: &str = "wss://eventsub.wss.twitch.tv/ws";
        // const EVENTSUB_SERVER_HOST: &str = "ws://localhost:8000/ws";

        loop {
            log::debug!("Connecting to EventSub WebSocket, url={EVENTSUB_SERVER_HOST}");

            let ws = match self.http.get(EVENTSUB_SERVER_HOST).upgrade().send().await {
                Ok(ws) => ws,
                Err(err) => {
                    log::error!(
                        "Error occurred while trying to connect to EventSub WebSocket: {err:?}"
                    );
                    tokio::time::sleep(Duration::from_secs(5)).await;
                    continue;
                }
            };

            let ws = match ws.into_websocket().await {
                Ok(ws) => ws,
                Err(err) => {
                    log::error!(
                        "Error occurred while trying to create WebSocket from upgrade: {err:?}"
                    );
                    tokio::time::sleep(Duration::from_secs(5)).await;
                    continue;
                }
            };

            let (tx, rx) = ws.split();

            *websocket_tx = Some(Arc::new(Mutex::new(tx)));

            let shared = self.shared();
            tauri::async_runtime::spawn(ForceSendFuture::new(async move {
                let _ = shared.run_recv_loop(rx).await;
            }));

            break websocket_tx.as_ref().unwrap().clone();
        }
    }

    async fn run_recv_loop(&self, mut rx: SplitStream) -> Result<()> {
        let shared = self.shared();
        let guard = DropGuard::new(move || {
            tauri::async_runtime::spawn(async move {
                let mut websocket_tx = shared.websocket_tx.write().await;
                *websocket_tx = None;
                tokio::time::sleep(Duration::from_secs(5)).await;
            });
        });

        let shared = self.shared();
        let mut instant = Instant::now();

        loop {
            tokio::select! {
                _ = tokio::time::sleep_until(instant + Duration::from_secs(10)) => {
                    instant = Instant::now();
                    let shared = shared.clone();
                    tauri::async_runtime::spawn(async move {
                        shared.update_stream_info().await
                    });
                }

                message = rx.try_next() => {
                     match message {
                        Ok(message) => match message {
                            Some(message) => {
                                let shared = shared.clone();
                                tauri::async_runtime::spawn(async move {
                                    shared.process_ws_message(message).await
                                });
                            }

                            None => {
                                log::warn!("No message?");
                                break;
                            }
                        }

                        Err(err) => {
                            log::error!("Error while receiving WebSocket message: {err:?}");
                            break;
                        }
                    }
                }
            }
        }

        let mut session_id = self.lock_write_websocket_session().await;
        // TODO: Handle reconnect
        session_id.take();
        drop(session_id);
        drop(guard);

        let handlers = self.handlers.read().await;
        for handler in &*handlers {
            let _ = self
                .app
                .service_tx()
                .send(ServiceEvent::ServiceDisconnected {
                    id: handler.service_id.clone(),
                });
        }
        drop(handlers);

        let shared = self.shared();
        tauri::async_runtime::spawn(ForceSendFuture::new(async move {
            shared.resubscribe_all().await;
        }));

        Ok(())
    }

    async fn start_hermes_gateway(&self, id: String) -> Result<()> {
        let prefs = self.app.lock_prefs().await;
        let service = prefs.get_service_by_id(&id).unwrap().clone();
        drop(prefs);

        let token = self.authenticate().await?;

        let login = extract_login(&service.url).unwrap();
        log::trace!("Login name: {:?}", login);

        let user = self
            .client
            .get_user_from_login(&Nickname::new(login), &token)
            .await?
            .unwrap();

        let mut hermes = self.hermes_handle.lock().await;
        if let Some(hermes) = &*hermes {
            hermes.subscribe(id.clone(), user.id.to_string()).await?;
            return Ok(());
        }

        let client = HermesClient::new_shared(self.shared(), self.app.clone());
        client.subscribe(id.clone(), user.id.to_string()).await?;
        *hermes = Some(client);
        Ok(())
    }

    async fn unsubscribe_hermes(&self, id: String) -> Result<()> {
        let hermes = self.hermes_handle.lock().await;
        if let Some(hermes) = &*hermes {
            hermes.unsubscribe(id.clone()).await?;
            return Ok(());
        }

        Ok(())
    }

    async fn unsubscribe_eventsub(&self, id: String) -> Result<()> {
        if let Some(handler) = self.get_handler(id.clone()).await {
            let _ = handler.unsubscribe().await;
        }

        let mut handlers = self.handlers.write().await;
        handlers.retain(|h| h.service_id != id);

        Ok(())
    }

    async fn create_subscription_inner<E: EventSubscription + Send>(
        &self,
        subscription: E,
        token: &UserToken,
    ) -> Result<CreateEventSubSubscription<E>> {
        let lock = self.lock_read_websocket_session().await;
        let session = lock.as_ref().unwrap().clone();
        drop(lock);

        let sub = self
            .client
            .create_eventsub_subscription(subscription, Transport::websocket(session), token)
            .await?;

        Ok(sub)
    }

    /// Creates a subscription to EventSub.
    ///
    /// Called when a service is enabled.
    async fn subscribe_eventsub(&self, id: String) -> Result<()> {
        let handler = self.ensure_handler(id.clone()).await?;
        handler.subscribe().await?;
        Ok(())
    }

    async fn authenticate(&self) -> Result<UserToken> {
        let pending = self.pending_auth.lock().await;
        if let Some(info) = &*pending {
            self.app.service_tx().send(ServiceEvent::RequiresSignIn {
                platform: CommentPlatform::Twitch,
                code: Some(info.user_code.clone()),
                url: info.verification_uri.clone(),
                expires_in: info.expires_in,
            })?;
            return Err(TwitchError::PendingDeviceCodeFlow)?;
        }
        drop(pending);

        let mut lock = self.authenticate_lock.lock().await;

        if let Some(token) = &mut *lock {
            let mut last_validated_token = self.last_validated_token.lock().await;
            if Instant::now() - last_validated_token.clone() > Duration::from_secs(10) {
                *last_validated_token = Instant::now();
                if let Ok(_) = token.validate_token(self.client.get_client()).await {
                    return Ok(token.clone());
                }
            } else {
                if !token.is_elapsed() {
                    return Ok(token.clone());
                }
            }
            drop(last_validated_token);

            log::debug!("Trying to refresh tokens...");

            if let Ok(_) = token.refresh_token(&self.client).await {
                let token = token.clone();
                let save = UserTokenModel::new(&token);
                if let Ok(entry) = Entry::new("com.yuieii.mofuchat", "token") {
                    entry.set_password(&serde_json::to_string(&save)?)?;
                }
                return Ok(token.clone());
            }

            // Invalidate the local token before anyone request the local token again.
            *lock = None;
        }

        log::warn!("No locally stored valid credential, attempt to start authenticate");

        let scopes = vec![
            Scope::ChannelReadRedemptions,
            Scope::UserReadChat,
            Scope::ChannelReadSubscriptions,
            Scope::BitsRead,
        ];

        let entry = Entry::new("com.yuieii.mofuchat", "token")?;
        let shared = self.shared();
        let scopes_clone = scopes.clone();
        drop(lock);

        let result = (async move {
            let mut lock = shared.authenticate_lock.lock().await;
            if let Some(token) = &*lock {
                return Ok(token.clone());
            }

            let entry = Entry::new("com.yuieii.mofuchat", "token")?;
            let password = entry.get_password().map_err(|err| {
                TwitchError::General(format!(
                    "Failed to get credential from secure storage: {err:?}"
                ))
            })?;

            let m = serde_json::from_str::<UserTokenModel>(&password).map_err(|err| {
                TwitchError::General(format!(
                    "Failed to deserialize info from secure storage: {err:?}"
                ))
            })?;

            let res = m
                .try_into_token(&shared.client)
                .await
                .map_err(|err| TwitchError::General(format!("Failed to authenticate: {err:?}")))?;

            let local_scopes = res.scopes();
            for scope in &scopes_clone {
                if !local_scopes.contains(scope) {
                    log::warn!("Scopes mismatch!");
                    log::warn!("The scopes we have: {:?}", res.scopes());
                    log::warn!("The scopes we need: {:?}", scopes_clone);

                    Err(TwitchError::General("Scopes mismatch".into()))?;
                }
            }

            *lock = Some(res.clone());
            return Result::<UserToken>::Ok(res);
        })
        .await;

        match result {
            Err(err) => {
                log::error!("{:?}", err);
            }
            Ok(token) => {
                return Ok(token);
            }
        }

        log::debug!("Check local token again...");

        let mut lock = self.authenticate_lock.lock().await;
        if let Some(token) = &*lock {
            return Ok(token.clone());
        }

        log::debug!("Starting device code auth...");

        let mut builder = DeviceUserTokenBuilder::new(CLIENT_ID, scopes);

        let info = builder.start(&self.client).await?;
        log::debug!("Device code: {:?}", info.verification_uri);

        let mut pending = self.pending_auth.lock().await;
        *pending = Some(info.clone());
        drop(pending);

        self.app.service_tx().send(ServiceEvent::RequiresSignIn {
            platform: CommentPlatform::Twitch,
            code: Some(info.user_code.clone()),
            url: info.verification_uri.clone(),
            expires_in: info.expires_in,
        })?;

        let result = builder
            .wait_for_code(&self.client, async |duration| {
                tokio::time::sleep(duration).await;
            })
            .await;

        let mut pending = self.pending_auth.lock().await;
        *pending = None;
        drop(pending);

        let result = result?;
        log::debug!("Device code finished");

        let save = UserTokenModel::new(&result);
        entry.set_password(&serde_json::to_string(&save)?)?;

        *lock = Some(result.clone());
        drop(lock);

        log::debug!("Saved credential to secure storage");
        Ok(result)
    }
}

#[async_trait]
impl ServiceAdapter for TwitchServiceAdapter {
    async fn can_handle(&self, service: &Service) -> bool {
        extract_login(&service.url).is_some()
    }

    async fn can_activate(&self, service: &Service) -> bool {
        if self.get_handler(service.id.to_string()).await.is_some() {
            return true;
        }

        let Some(login) = extract_login(&service.url) else {
            return false;
        };

        let mut variables = HashMap::new();
        variables.insert("login".into(), login.clone());

        #[derive(Debug, Clone, Serialize)]
        struct GraphQL {
            query: String,
            variables: HashMap<String, String>,
        }

        #[derive(Debug, Clone, Deserialize)]
        struct GraphQLData {
            user: Option<HashMap<String, serde_json::Value>>,
        }

        #[derive(Debug, Clone, Deserialize)]
        struct GraphQLResponse {
            data: GraphQLData,
        }

        let result: Result<bool> = async move {
            let result = self
                .http
                .post("https://gql.twitch.tv/gql")
                .header("Client-ID", "kimne78kx3ncx6brgo4mv6wki5h1ko")
                .header("Content-Type", "application/json")
                .body(serde_json::to_string(&GraphQL {
                    query: r#"
                        query GetUser($login: String!) {
                            user(login: $login) {
                                id
                            }
                        }
                    "#
                    .into(),
                    variables,
                })?)
                .build()?;

            let response: GraphQLResponse = self.http.execute(result).await?.json().await?;
            Ok(response.data.user.is_some())
        }
        .await;

        match result {
            Ok(result) => result,
            Err(_) => true,
        }
    }

    async fn run(&self, service_id: String) -> Result<()> {
        self.subscribe_eventsub(service_id.clone()).await?;
        Ok(())
    }

    /// Called when the user deactivates the service.
    async fn dispose(&self, service_id: String) -> Result<()> {
        self.unsubscribe_eventsub(service_id.clone()).await?;
        self.unsubscribe_hermes(service_id).await?;
        Ok(())
    }

    async fn terminate(&self) {
        if let Some(handle) = &*self.loop_handle.lock().await {
            handle.abort();
        }
    }
}
