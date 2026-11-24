use std::sync::Weak;
use std::{collections::HashMap, sync::Arc, time::Duration};
use std::collections::HashSet;
use async_trait::async_trait;
use chrono::{DateTime, Local, TimeDelta};
use futures_util::{SinkExt, TryStreamExt};
use keyring::Entry;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tauri::async_runtime::JoinHandle;
use tokio::sync::{Mutex, RwLock, RwLockReadGuard, RwLockWriteGuard};

use twitch_api::eventsub::channel::chat::message::Reply;
use twitch_api::eventsub::channel::custom_power_up_redemption::{ChannelCustomPowerUpRedemptionAddV1, ChannelCustomPowerUpRedemptionAddV1Payload};
use twitch_api::helix::points::{CustomReward, GetCustomRewardRedemptionRequest};
use twitch_api::{HelixClient, eventsub, helix, twitch_oauth2, types};
use twitch_api::common::chat::{Fragment, Message};
use twitch_api::eventsub::channel::*;
use twitch_api::eventsub::stream::{StreamOfflineV1, StreamOfflineV1Payload, StreamOnlineV1, StreamOnlineV1Payload};
use twitch_api::eventsub::*;
use twitch_api::helix::Scope;
use twitch_api::helix::chat::{BadgeSet, GetChannelChatBadgesRequest, GetGlobalChatBadgesRequest};
use twitch_api::helix::streams::Stream;
use twitch_api::twitch_oauth2::id::DeviceCodeResponse;
use twitch_api::twitch_oauth2::tokens::errors::RetrieveTokenError;
use twitch_api::types::{EmoteUrlBuilder, EventSubId, UserId, UserIdRef};

use twitch_api::{
    twitch_oauth2::{
        AccessToken, ClientId, DeviceUserTokenBuilder, RefreshToken, TwitchToken, UserToken,
        client::Client,
    },
    types::Nickname,
};

use eyre::Result;
use reqwest_websocket::Upgrade;
use thiserror::Error;
use twitch_api::helix::channels::ChannelInformation;
use twitch_api::helix::users::GetUsersRequest;
use crate::comments::{CommentPlatform, CommonCommentData, Either, TwitchCommentData, UserBadge};
use crate::prefs::Service;
use crate::services::AppEvent;
use crate::{
    comments::{Comment, CommentData, CommentRenderer},
    services::{ServiceEvent, adapter::ServiceAdapter},
    state::ManagerExt,
};

const CLIENT_ID: &str = env!("TWITCH_CLIENT_ID");

#[derive(Error, Clone, Debug)]
enum TwitchError {
    #[error("Pending device code flow authentication")]
    PendingDeviceCodeFlow,

    #[error("Internal error: {0}")]
    InternalError(String),

    #[error("General error: {0}")]
    General(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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
                    RetrieveTokenError::ValidationError { error, .. } => {
                        log::error!("Could not validate the token! {:?}", error);
                    }
                    RetrieveTokenError::RefreshTokenError { error, .. } => {
                        log::error!("Could not refresh the token! {:?}", error);
                    }
                    _ => {}
                }
                Err(err)
            }
        }?;

        Ok(token)
    }
}

pub struct TwitchServiceAdapter {
    client: HelixClient<'static, reqwest::Client>,
    authenticate_lock: Mutex<Option<UserToken>>,
    websocket_active: Mutex<()>,
    websocket_session: Arc<RwLock<Option<String>>>,

    subscribe_entry: Mutex<()>,
    subscriptions: Arc<RwLock<HashMap<String, Vec<EventSubId>>>>,

    global_badges: Mutex<Option<(Vec<BadgeSet>, DateTime<Local>)>>,

    last_reward_comment: Mutex<Option<Comment>>,

    pending_auth: Mutex<Option<DeviceCodeResponse>>,
    loop_handle: Mutex<Option<JoinHandle<()>>>,
    
    /// Broadcaster User ID -> Service ID lookup
    id_service_lookup: Arc<RwLock<HashMap<String, String>>>,

    /// Service ID -> Broadcaster User ID lookup
    service_id_lookup: Arc<RwLock<HashMap<String, String>>>,

    weak_self: Weak<Self>
}

fn build_renderers<'a>(message: &'a Message, reply: impl Into<Option<&'a Reply>>) -> Vec<CommentRenderer> {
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
            Fragment::Text { text } => CommentRenderer::Text {
                content: text.into(),
            },
            Fragment::Emote { text, emote } => CommentRenderer::Emote {
                name: text.into(),
                url: EmoteUrlBuilder::new(&emote.id)
                    .animation_default()
                    .size_3x()
                    .render(),
            },
            Fragment::Mention { text, .. } => CommentRenderer::Mention {
                content: text[1..].into(),
            },
            Fragment::Cheermote { cheermote, .. } => CommentRenderer::TwitchCheermote {
                name: cheermote.prefix.clone(),
                url: format!(
                    "https://d3aqoihi2n8ty8.cloudfront.net/actions/{}/dark/animated/{}/4.gif",
                    cheermote.prefix, cheermote.tier
                ),
                bits: cheermote.bits as u32,
            },
            _ => CommentRenderer::Text {
                content: "?".into(),
            },
        })
        .collect()
}

async fn get_badges_from_recent_comments(service_id: &str, user_id: &UserId, app: &AppHandle) -> Vec<UserBadge> {
    let comments = app.lock_comments().await;
    comments.iter()
        .rev()
        .filter(|c| c.id == service_id)
        .map(|c| c.data.common_data())
        .find(|c| c.user_id == format!("tw-{}", user_id.clone()))
        .map(|c| c.badges.clone())
        .unwrap_or_default()
}

impl TwitchServiceAdapter {
    pub fn new_shared() -> Arc<Self> {
        Arc::new_cyclic(|weak| Self {
            client: HelixClient::default(),
            authenticate_lock: Mutex::new(None),
            websocket_active: Mutex::new(()),
            websocket_session: Arc::new(RwLock::new(None)),
            subscribe_entry: Mutex::new(()),
            subscriptions: Arc::new(RwLock::new(HashMap::new())),
            global_badges: Mutex::new(None),

            last_reward_comment: Mutex::new(None),

            pending_auth: Mutex::new(None),
            loop_handle: Mutex::new(None),

            id_service_lookup: Arc::new(RwLock::new(HashMap::new())),
            service_id_lookup: Arc::new(RwLock::new(HashMap::new())),

            weak_self: weak.clone()
        })
    }

    fn shared(&self) -> Arc<Self> {
        self.weak_self.upgrade().expect("Should be able to upgrade from weak self")
    }

    async fn lock_read_websocket_session(&self) -> RwLockReadGuard<'_, Option<String>> {
        self.websocket_session.read().await
    }

    async fn lock_write_websocket_session(&self) -> RwLockWriteGuard<'_, Option<String>> {
        self.websocket_session.write().await
    }

    async fn lock_write_subscriptions(&self) -> RwLockWriteGuard<'_, HashMap<String, Vec<EventSubId>>> {
        self.subscriptions.write().await
    }

    fn extract_login(url: &str) -> Option<String> {
        url.trim()
            .trim_end_matches('/')
            .split("twitch.tv/")
            .nth(1)?
            .split(&['/', '?'][..])
            .next()
            .filter(|s| !s.is_empty())
            .map(|s| s.to_lowercase())
    }

    /// Get Twitch global badges via Helix.
    async fn get_global_badges(&self, token: &UserToken) -> Result<Vec<BadgeSet>> {
        let mut lock = self.global_badges.lock().await;

        if let Some((badges, time)) = &*lock {
            if Local::now() - time <= TimeDelta::minutes(30) {
                return Ok(badges.clone());
            }
        }

        let badges = self
            .client
            .req_get(GetGlobalChatBadgesRequest::new(), token)
            .await?
            .data;

        *lock = Some((badges.clone(), Local::now()));
        Ok(badges)
    }

    async fn process_comment(
        &self,
        payload: ChannelChatMessageV1Payload,
        app: &AppHandle,
    ) -> Result<()> {
        log::trace!("--- Start processing comment ---- first");
        let id = self.query_service_by_user_id(payload.broadcaster_user_id.as_str()).await.expect("Service lookup failed");

        log::trace!("--- Start processing comment");
        let token = self.authenticate(app).await?;

        log::trace!("--- Getting chatter info: needs avatar");

        let chatter = self
            .client
            .get_user_from_id(&payload.chatter_user_id, &token)
            .await?
            .unwrap();

        let service = app
            .lock_prefs()
            .await
            .get_service_by_id(&id)
            .unwrap()
            .clone();

        log::trace!("--- Getting badges: needs icon URL");

        let global_badges = self.get_global_badges(&token).await?;

        let channel_badges = self
            .client
            .req_get(
                GetChannelChatBadgesRequest::broadcaster_id(payload.broadcaster_user_id),
                &token,
            )
            .await?
            .data;

        let badges = payload
            .badges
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
                    .unwrap_or_else(|| UserBadge {
                        url: "".into(),
                        label: "Unknown".into(),
                    })
            })
            .collect();

        log::trace!("--- Transforming fragments into renderer");

        let renderers = build_renderers(&payload.message, &payload.reply);

        let comment = Comment {
            id: service.id.clone(),
            url: service.url.clone(),
            service: CommentPlatform::Twitch,
            color: service.color.clone(),
            data: CommentData::Twitch(TwitchCommentData {
                base: CommonCommentData {
                    id: format!("tw-{}", payload.message_id.as_str()),
                    user_id: format!("tw-{}", payload.chatter_user_id.as_str()),
                    timestamp: Local::now().to_utc().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
                    name: payload.chatter_user_login.into(),
                    display_name: payload.chatter_user_name.into(),
                    nickname: None,
                    profile_image: chatter.profile_image_url,
                    reply_comment_id: payload.reply.map(|r| format!("tw-{}", r.parent_message_id.to_string())),
                    badges,
                    renderers,
                    ..Default::default()
                },
                bits: payload.cheer.map(|c| c.bits),
                ..Default::default()
            }),
        };

        match payload.channel_points_custom_reward_id {
            Some(_) => {
                log::trace!("--- Storing reward comment...");
                let mut lock = self.last_reward_comment.lock().await;
                lock.replace(comment);
            }

            None => {
                log::trace!("--- Pushing comment event...");
                app.push_comment(comment).await?;
            }
        }

        Ok(())
    }

    async fn update_stream_info(&self, app: &AppHandle) -> Result<()> {
        let lookup = self.id_service_lookup.read().await;
        let keys: Vec<_> = lookup.keys().map(|c| c.clone()).collect();
        drop(lookup);

        let token = self.authenticate(app).await?;

        let stream_ids = keys.clone();
        let streams: Vec<Stream> = self.client
            .get_streams_from_ids(&stream_ids[..].into(), &token)
            .try_collect()
            .await?;

        let channel_ids = keys.clone();
        let channels: Vec<ChannelInformation> = self.client
            .get_channels_from_ids(&channel_ids[..].into(), &token)
            .try_collect()
            .await?;

        let user = self.client.req_get(
            GetUsersRequest::new(),
            &token
        ).await?.data.first().expect("Self user must be available").clone();

        for channel in &channels {
            let user_id = channel.broadcaster_id.to_string();
            let stream = streams.iter().find(|s| s.user_id.as_str() == user_id);

            let id = self.query_service_by_user_id(user_id.as_str()).await?;
            let followers = self.client
                .get_total_channel_followers(user_id, &token)
                .await?;

            app.event_tx().send(AppEvent::StreamInfoUpdate {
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

    async fn process_stream_offline(&self, payload: StreamOfflineV1Payload, app: &AppHandle) -> Result<()> {
        let id = self.query_service_by_user_id(payload.broadcaster_user_id.as_str()).await.expect("Service lookup failed");
        app.event_tx().send(AppEvent::StreamInfoInvalidate { service: id })?;
        Ok(())
    }

    async fn process_power_up(&self, payload: ChannelCustomPowerUpRedemptionAddV1Payload, app: &AppHandle) -> Result<()> {
        log::trace!("--- Start processing power up ---- first");
        let id = self.query_service_by_user_id(payload.broadcaster_user_id.as_str()).await.expect("Service lookup failed");

        log::trace!("--- Start processing power up");
        let token = self.authenticate(app).await?;

        let payload_clone = payload.clone();

        log::trace!("--- Getting chatter info: needs avatar");

        let chatter = self
            .client
            .get_user_from_id(&payload.user_id, &token)
            .await?
            .unwrap();

        let service = app
            .lock_prefs()
            .await
            .get_service_by_id(&id)
            .unwrap()
            .clone();

        log::trace!("--- Getting badge from previous comments");

        let badges = get_badges_from_recent_comments(
            &id, &payload.user_id, app
        ).await;

        // TODO: This heavily rely on the behavior that EventSub sends chat event then redemption event.
        // The order of event matters!
        let mut reward_comment = self.last_reward_comment.lock().await;
        let renderers = reward_comment
            .take()
            .map(|c| c.data.into_common_data().renderers)
            .unwrap_or_default();
        drop(reward_comment);

        log::trace!("--- Getting reward detail");

        let reward = self.client.get_custom_power_ups(
            payload.broadcaster_user_id, 
            &[payload.custom_power_up.id.as_str()][..].into(), 
            &token
        ).await?.first().expect("Custom reward should exist").clone();

        log::trace!("--- Pushing redemption as comment event...");

        app.push_comment(Comment {
            id: service.id.clone(),
            url: service.url.clone(),
            service: CommentPlatform::Twitch,
            color: service.color.clone(),
            data: CommentData::Twitch(TwitchCommentData {
                base: CommonCommentData {
                    id: format!("tw-{}", payload.id.as_str()),
                    user_id: format!("tw-{}", payload.user_id.as_str()),
                    timestamp: Local::now().to_utc().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
                    name: payload.user_login.into(),
                    display_name: payload.user_name.into(),
                    has_gift: true,
                    profile_image: chatter.profile_image_url,
                    badges,
                    renderers,
                    ..Default::default()
                },
                origin: serde_json::to_string(&payload_clone)?,
                bits: Some(payload.custom_power_up.bits as usize),
                reward: Some(Either::Right(reward)),
                redemption: Some(Either::Right(payload_clone)),
                ..Default::default()
            }),
        }).await?;

        // app.service_tx().send(ServiceEvent::TwitchRedemptionCreated { 
        //     service: id, 
        //     redemption: payload 
        // })?;
        Ok(())
    }

    async fn process_redemption(&self, payload: ChannelPointsCustomRewardRedemptionAddV1Payload, app: &AppHandle) -> Result<()> {
        log::trace!("--- Start processing redemption ---- first");
        let id = self.query_service_by_user_id(payload.broadcaster_user_id.as_str()).await.expect("Service lookup failed");

        log::trace!("--- Start processing redemption");
        let token = self.authenticate(app).await?;

        let payload_clone = payload.clone();

        log::trace!("--- Getting chatter info: needs avatar");

        let chatter = self
            .client
            .get_user_from_id(&payload.user_id, &token)
            .await?
            .unwrap();

        let service = app
            .lock_prefs()
            .await
            .get_service_by_id(&id)
            .unwrap()
            .clone();

        log::trace!("--- Getting badge from previous comments");

        let comments = app.lock_comments().await;
        let badges = comments
            .iter()
            .rev()
            .filter(|c| c.id == id)
            .map(|c| c.data.common_data())
            .find(|c| c.user_id == format!("tw-{}", payload.user_id.clone()))
            .map(|c| c.badges.clone())
            .unwrap_or_default();
        drop(comments);

        // TODO: This heavily rely on the behavior that EventSub sends chat event then redemption event.
        // The order of event matters!
        let mut reward_comment = self.last_reward_comment.lock().await;
        let renderers = reward_comment
            .take()
            .map(|c| c.data.into_common_data().renderers)
            .unwrap_or_default();
        drop(reward_comment);

        log::trace!("--- Getting reward detail");

        let reward = self.client.get_custom_rewards(
            payload.broadcaster_user_id, 
            false, 
            &[payload.reward.id.as_str()][..].into(), 
            &token
        ).await?.first().expect("Custom reward should exist").clone();

        log::trace!("--- Pushing redemption as comment event...");

        app.push_comment(Comment {
            id: service.id.clone(),
            url: service.url.clone(),
            service: CommentPlatform::Twitch,
            color: service.color.clone(),
            data: CommentData::Twitch(TwitchCommentData {
                base: CommonCommentData {
                    id: format!("tw-{}", payload.id.as_str()),
                    user_id: format!("tw-{}", payload.user_id.as_str()),
                    timestamp: Local::now().to_utc().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
                    name: payload.user_login.into(),
                    display_name: payload.user_name.into(),
                    profile_image: chatter.profile_image_url,
                    badges,
                    renderers,
                    ..Default::default()
                },
                origin: serde_json::to_string(&payload_clone)?,
                reward: Some(Either::Left(reward)),
                redemption: Some(Either::Left(payload_clone)),
                ..Default::default()
            }),
        }).await?;

        // app.service_tx().send(ServiceEvent::TwitchRedemptionCreated { 
        //     service: id, 
        //     redemption: payload 
        // })?;
        Ok(())
    }

    async fn query_service_by_user_id(&self, id: &str) -> Result<String> {
        let service_lookup = self.id_service_lookup.read().await;
        let id = service_lookup.get(id).map(|s| s.clone())
            .ok_or(TwitchError::InternalError("".into()))?;
        drop(service_lookup);

        Ok(id)
    }

    async fn process_payload(&self, event: Event, app: &AppHandle) -> Result<()> {
        match event {
            Event::ChannelChatMessageV1(Payload { message, .. }) => match message {
                eventsub::Message::Notification(payload) => {
                    self.process_comment(payload, app).await?;
                }
                _ => {}
            }

            Event::StreamOnlineV1(Payload { message, .. }) => match message {
                eventsub::Message::Notification(..) => {
                    self.update_stream_info(app).await?;
                }
                _ => {}
            }

            Event::StreamOfflineV1(Payload { message, .. }) => match message {
                eventsub::Message::Notification(payload) => {
                    self.process_stream_offline(payload, app).await?;
                }
                _ => {}
            }

            Event::ChannelPointsCustomRewardRedemptionAddV1(Payload { message, .. }) => match message {
                eventsub::Message::Notification(payload) => {
                    self.process_redemption(payload, app).await?;
                }
                _ => {}
            }

            Event::ChannelCustomPowerUpRedemptionAddV1(Payload { message, .. }) => match message {
                eventsub::Message::Notification(payload) => {
                    self.process_power_up(payload, app).await?;
                }
                _ => {}
            }

            _ => {
                log::debug!("Event not handled: {event:?}")
            }
        }
        Ok(())
    }

    async fn process_ws_event(&self, frame: &str, app: &AppHandle) -> Result<()> {
        match Event::parse_websocket(frame)? {
            EventsubWebsocketData::Welcome { payload, .. } => {
                let mut session_id = self.lock_write_websocket_session().await;
                session_id.replace(payload.session.id.into_owned());
                drop(session_id);

                let prefs = app.lock_prefs().await;
                let ids: Vec<_> = prefs.services.iter()
                    .filter(|s| s.enabled && self.can_handle(&s.url))
                    .map(|s| s.id.clone()).collect();
                drop(prefs);

                for id in ids {
                    self.subscribe_eventsub(id, app).await?;
                }
            }
            EventsubWebsocketData::Reconnect { .. } => {
                let mut session_id = self.lock_write_websocket_session().await;
                // TODO: Handle reconnect
                session_id.take();
                drop(session_id);
            }
            EventsubWebsocketData::Notification { payload, .. } => {
                self.process_payload(payload, app).await?;
            }
            _ => {}
        }

        Ok(())
    }

    async fn process_ws_message(&self, ws: &mut reqwest_websocket::WebSocket, message: reqwest_websocket::Message, app: &AppHandle) -> Result<()> {
        log::trace!("process_ws_message: {message:?}");
        match message {
            reqwest_websocket::Message::Text(text) => {
                self.process_ws_event(&text, &app).await?;
            }

            reqwest_websocket::Message::Ping(bytes) => {
                ws.send(reqwest_websocket::Message::Pong(bytes)).await?;
                let _ = self.update_stream_info(&app).await;
            }

            reqwest_websocket::Message::Close { code, reason } => {
                log::warn!("Connection closed!!! code={code:?} reason={reason:?}");
            }

            _ => {}
        }

        Ok(())
    }

    async fn gateway_once(&self, app: &AppHandle) -> Result<()> {
        let prefs = app.lock_prefs().await;
        let ids: Vec<_> = prefs.services.iter()
            .filter(|s| s.enabled && self.can_handle(&s.url))
            .map(|s| s.id.clone()).collect();
        drop(prefs);

        if ids.is_empty() {
            return Ok(());
        }

        let token = self.user_token().await?;

        let _token = match token {
            Some(token) => token,
            None => self.authenticate(app).await?
        };

        log::trace!("Starting WebSocket gateway");
        let client = reqwest::Client::builder()
            .http1_only()
            .build()?;

        let mut ws = client.get("wss://eventsub.wss.twitch.tv/ws")
            .upgrade()
            .send()
            .await?
            .into_websocket().await?;

        log::debug!("Starting WebSocket gateway loop");
        loop {
            log::trace!("Waiting for next WebSocket message...");

            tokio::select! {
                _ = tokio::time::sleep(Duration::from_secs(10)) => {
                    self.update_stream_info(&app).await?;
                }

                message = ws.try_next() => {
                    match message {
                        Ok(message) => match message {
                            Some(message) => self.process_ws_message(&mut ws, message, app).await?,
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

        Ok(())
    }

    async fn gateway_loop(&self, app: AppHandle) {
        log::trace!("Checking gateway loop...");
        let Ok(_lock) = self.websocket_active.try_lock() else {
            log::trace!("Already has active WebSocket loop. Exiting for this one");
            return
        };
    
        log::trace!("Running gateway loop...");

        loop {
            if let Err(err) = self.gateway_once(&app).await {
                log::warn!("An error occurred while running gateway loop: {err:?}");
            } else {
                log::warn!("The gateway loop ended. Restarting loop...");
            }

            let _ = app.service_tx().send(ServiceEvent::PlatformDisconnected {
                platform: CommentPlatform::Twitch
            });

            // Clean up any current subscriptions because they are now invalid.

            let mut subs = self.lock_write_subscriptions().await;
            subs.clear();

            self.id_service_lookup.write().await.clear();
            self.service_id_lookup.write().await.clear();

            log::warn!("Not receiving WebSocket because ended");
            let _ = self.lock_write_websocket_session().await.take();

            tokio::time::sleep(Duration::from_secs(5)).await;
        }
    }

    async fn start_gateway(&self, id: String, app: &AppHandle) -> Result<()> {
        let session = self.lock_read_websocket_session().await;
        if session.is_some() {
            self.subscribe_eventsub(id, app).await?;
            return Ok(());
        }
        drop(session);

        let app = app.clone();
        let shared = self.shared();

        let prefs = app.lock_prefs().await;
        let service = prefs.get_service_by_id(&id).unwrap().clone();
        let sid = service.id.clone();
        drop(prefs);

        let id_clone = id.clone();
        let app_clone = app.clone();
        let app = app.clone();
        let mut loop_handle = self.loop_handle.lock().await;
        let handle = tauri::async_runtime::spawn(async move {
            shared.gateway_loop(app).await;
        });
        *loop_handle = Some(handle);

        self.subscribe_eventsub(id_clone, &app_clone).await?;
        Ok(())
    }

    async fn unsubscribe_eventsub(&self, id: String, app: &AppHandle) -> Result<()> {
        let token = self.authenticate(app).await?;

        let mut subs = self.lock_write_subscriptions().await;
        if let Some(subs) = subs.get(&id) {
            for sub_id in subs {
                self.client
                    .delete_eventsub_subscription(sub_id, &token)
                    .await?;
            }
            
            app.service_tx().send(ServiceEvent::ServiceDeactivated {
                id: id.clone(),
            })?;

            app.event_tx().send(AppEvent::StreamInfoInvalidate { service: id.clone() })?;

            let mut id_lookup = self.service_id_lookup.write().await;
            let mut service_lookup = self.id_service_lookup.write().await;
            let user_id = id_lookup.get(&id).expect(&format!("Failed to lookup user ID by service ID: {id:?}")).clone();
            id_lookup.remove(&id);
            service_lookup.remove(&user_id);
        }

        subs.remove(&id);

        Ok(())
    }

    async fn create_subscription<E: EventSubscription + Send>(&self, subscription: E, service: &Service, token: &UserToken) -> Result<()> {
        let mut subs = self.lock_write_subscriptions().await;

        if let Ok(sub) = self
            .client
            .create_eventsub_subscription(
                subscription,
                Transport::websocket(self.lock_read_websocket_session().await.as_ref().unwrap()),
                token,
            )
            .await
        {
            let sub_id = sub.id.clone();
            subs.entry(service.id.clone())
                .and_modify(|e| e.push(sub_id.clone()))
                .or_insert_with(|| vec![sub_id.clone()]);
        }

        Ok(())
    }

    /// Creates a subscription to EventSub.
    /// 
    /// Called when a service is enabled.
    async fn subscribe_eventsub(&self, id: String, app: &AppHandle) -> Result<()> {
        let _lock = self.subscribe_entry.lock().await;

        let id_lookup = self.service_id_lookup.read().await;
        if id_lookup.get(&id).is_some() {
            log::debug!("Not creating EventSub subscriptions for service {id:?} because we already have them");
            return Ok(())
        }
        drop(id_lookup);

        log::debug!("Creating EventSub subscriptions for service {id:?}");

        let token = match self.authenticate(app).await {
            Ok(token) => token,
            Err(err) => return Err(err.into()),
        };

        let prefs = app.lock_prefs().await;
        let service = prefs.get_service_by_id(&id).unwrap().clone();
        drop(prefs);

        let login = Self::extract_login(&service.url).unwrap();
        log::trace!("Login name: {:?}", login);

        let user = self
            .client
            .get_user_from_login(&Nickname::new(login), &token)
            .await?
            .unwrap();

        log::trace!("User ID: {:?}", user.id.clone());

        log::trace!("Waiting for WebSocket session ID to be available...");
        loop {
            let session = self.lock_read_websocket_session().await;
            let is_none = session.is_none();
            drop(session);

            if !is_none {
                break;
            }
            
            tokio::time::sleep(Duration::from_millis(100)).await;
        }

        log::trace!("Sending requests for creating subscriptions...");

        self.create_subscription(
            ChannelChatMessageV1::new(user.id.clone(), token.user_id.clone()), 
            &service, &token).await?;

        self.create_subscription(
            StreamOnlineV1::broadcaster_user_id(user.id.clone()), 
            &service, &token).await?;
        
        self.create_subscription(
            StreamOfflineV1::broadcaster_user_id(user.id.clone()), 
            &service, &token).await?;

        self.create_subscription(
            ChannelUpdateV2::broadcaster_user_id(user.id.clone()),
            &service, &token).await?;

        self.create_subscription(
            ChannelPointsCustomRewardRedemptionAddV1::broadcaster_user_id(user.id.clone()), 
            &service, &token).await?;

        self.create_subscription(
            ChannelCustomPowerUpRedemptionAddV1::broadcaster_user_id(user.id.clone()), 
            &service, &token).await?;

        app.service_tx()
            .send(ServiceEvent::ServiceConnected {
                id: service.id.clone(),
            })?;

        let shared = self.shared();
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            let _ = shared.update_stream_info(&app).await;
        });

        let mut service_lookup = self.id_service_lookup.write().await;
        let mut id_lookup = self.service_id_lookup.write().await;
        service_lookup.insert(user.id.as_str().into(), service.id.clone());
        id_lookup.insert(service.id.clone(), user.id.as_str().into());

        Ok(())
    }

    async fn user_token(&self) -> Result<Option<UserToken>> {
        let lock = self.authenticate_lock.lock().await;

        if let Some(token) = &*lock {
            return Ok(Some(token.clone()));
        }

        Ok(None)
    }

    async fn authenticate(&self, app: &AppHandle) -> Result<UserToken> {
        let pending = self.pending_auth.lock().await;
        if let Some(info) = &*pending {
            app.service_tx()
                .send(ServiceEvent::RequiresSignIn {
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
            log::warn!("Validating token...");

            if !token.is_elapsed() {
                return Ok(token.clone());
            }

            log::debug!("Trying to refresh tokens...");

            if let Ok(_) = token.refresh_token(&self.client).await {
                let token = token.clone();
                let save = UserTokenModel::new(&token);
                let entry = Entry::new("com.yuieii.mofuchat", "token")?;
                entry.set_password(&serde_json::to_string(&save)?)?;
                return Ok(token.clone());
            }
        }

        log::warn!("No locally stored valid credential, attempt to start authenticate");

        let scopes = vec![
            Scope::ChannelReadRedemptions,
            Scope::ModeratorManageAnnouncements,
            Scope::UserReadChat,
            Scope::BitsRead,
        ];

        let entry = Entry::new("com.yuieii.mofuchat", "token")?;

        'a: {
            let password = entry.get_password()
                .map_err(|err| TwitchError::General(format!("Failed to get credential from secure storage: {err:?}")))?;

            let m = serde_json::from_str::<UserTokenModel>(&password)
                .map_err(|err| TwitchError::General(format!("Failed to deserialize info from secure storage: {err:?}")))?;

            let res = m.try_into_token(&self.client).await
                .map_err(|err| TwitchError::General(format!("Failed to authenticate: {err:?}")))?;

            let local_scopes = res.scopes();
            for scope in &scopes {
                if !local_scopes.contains(scope) {
                    log::warn!("Scopes mismatch!");
                    log::warn!("The scopes we have: {:?}", res.scopes());
                    log::warn!("The scopes we need: {:?}", scopes);

                    break 'a Result::<()>::Ok(());
                }
            }

            *lock = Some(res.clone());
            return Ok(res)
        }?;

        // {
        //     match password {
        //         Ok(t) => match serde_json::from_str::<UserTokenModel>(&t) {
        //             Ok(m) => match m.try_into_token(&self.client).await {
        //                 Ok(res) => {
        //                     if res.scopes() == scopes {
        //                         *lock = Some(res.clone());
        //                         return Ok(res);
        //                     } else {
        //                         log::error!("Scopes mismatch!");
        //                     }
        //                 }

        //                 Err(error) => {
        //                     log::error!("Failed to authenticate: {:?}", error);
        //                 }
        //             },

        //             Err(error) => {
        //                 log::error!(
        //                     "Failed to deserialize info from secure storage: {:?}",
        //                     error
        //                 );
        //             }
        //         },

        //         Err(error) => {
        //             log::error!("Failed to get credential from secure storage: {:?}", error);
        //         }
        //     }
        // };

        let mut builder = DeviceUserTokenBuilder::new(CLIENT_ID, scopes);

        let info = builder.start(&self.client).await?;
        log::trace!("Device code: {:?}", info.verification_uri);

        let mut pending = self.pending_auth.lock().await;
        *pending = Some(info.clone());
        drop(pending);

        app.service_tx()
            .send(ServiceEvent::RequiresSignIn {
                platform: CommentPlatform::Twitch,
                code: Some(info.user_code.clone()),
                url: info.verification_uri.clone(),
                expires_in: info.expires_in,
            })?;

        let result = builder
            .wait_for_code(&self.client, async |duration| {
                tokio::time::sleep(duration).await;
            })
            .await?;

        log::debug!("Device code finished");

        let mut pending = self.pending_auth.lock().await;
        *pending = None;
        drop(pending);

        let save = UserTokenModel::new(&result);
        entry.set_password(&serde_json::to_string(&save)?)?;

        log::debug!("Saved credential to secure storage");
        Ok(result)
    }
}

#[async_trait]
impl ServiceAdapter for TwitchServiceAdapter {
    fn can_handle(&self, service_url: &str) -> bool {
        Self::extract_login(&service_url).is_some()
    }

    async fn run(&self, channel_id: String, url: String, app: AppHandle) -> Result<()> {
        self.start_gateway(channel_id.clone(), &app).await?;
        Ok(())
    }

    async fn dispose(&self, service_id: String, app: AppHandle) -> Result<()> {
        self.unsubscribe_eventsub(service_id, &app).await?;
        Ok(())
    }

    async fn terminate(&self) {
        if let Some(handle) = &*self.loop_handle.lock().await {
            handle.abort();
        }
    }
}