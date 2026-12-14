use chrono::{Local, SecondsFormat};
use std::collections::HashMap;
use std::mem::ManuallyDrop;
use std::sync::{Arc, Weak};
use std::time::Duration;
use tauri::AppHandle;

use crate::comments::{
    Comment, CommentData, CommonCommentData, RedemptionUnion, RewardUnion,
    twitch::TwitchCommentData,
};
use crate::comments::{NotificationRenderer, RedeemableImage, RedeemableUnit};
use crate::services::twitch::TwitchServiceAdapter;
use crate::state::ManagerExt;
use eyre::Result;
use futures_util::{SinkExt, StreamExt, TryStreamExt};
use rand::{Rng, rng};
use reqwest_websocket::Upgrade;
use serde::{Deserialize, Serialize};
use tokio::sync::{Mutex, RwLock, RwLockWriteGuard};
use twitch_api::types::{GlobalCooldown, Image, Max, Timestamp};

pub struct DropGuard<F: FnOnce()>(ManuallyDrop<Option<F>>);

impl<F: FnOnce()> DropGuard<F> {
    pub fn new(f: F) -> Self {
        Self(ManuallyDrop::new(Some(f)))
    }

    pub fn dismiss(guard: Self) {
        let mut guard = ManuallyDrop::new(guard);
        let mut opt = unsafe { ManuallyDrop::take(&mut guard.0) };
        let _ = opt.take();
    }
}

impl<F: FnOnce()> Drop for DropGuard<F> {
    fn drop(&mut self) {
        if let Some(f) = unsafe { ManuallyDrop::take(&mut self.0) } {
            f()
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlowInFrame {
    id: String,
    parent_id: Option<String>,
    timestamp: Timestamp,
    #[serde(flatten)]
    event: Event,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FlowOutFrame {
    id: String,
    timestamp: String,
    #[serde(flatten)]
    request: HermesRequest,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WelcomePayload {
    #[serde(rename = "keepaliveSec")]
    keep_alive_sec: usize,
    recovery_url: String,
    session_id: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthenticateResponse {
    result: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubscribeResponse {
    result: String,
    subscription: Option<Subscription>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Subscription {
    id: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnsubscribeResponse {
    result: String,
    subscription: Option<Subscription>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Notification {
    subscription: Subscription,
    #[serde(flatten)]
    content: NotificationContent,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum NotificationContent {
    Pubsub {
        pubsub: String,
    },

    #[serde(untagged)]
    Unknown {
        #[serde(rename = "type")]
        type_: String,

        #[serde(flatten)]
        data: Option<serde_json::Value>,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
#[non_exhaustive]
pub enum Event {
    Welcome {
        welcome: WelcomePayload,
    },
    #[serde(rename = "keepalive")]
    KeepAlive,
    #[serde(rename_all = "camelCase")]
    AuthenticateResponse {
        authenticate_response: AuthenticateResponse,
    },
    #[serde(rename_all = "camelCase")]
    SubscribeResponse {
        subscribe_response: SubscribeResponse,
    },
    #[serde(rename_all = "camelCase")]
    UnsubscribeResponse {
        unsubscribe_response: UnsubscribeResponse,
    },
    Notification {
        notification: Notification,
    },

    #[serde(untagged)]
    Unknown(serde_json::Value),
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubscribeRequest {
    id: String,
    #[serde(flatten)]
    kind: SubscribeKind,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnsubscribeRequest {
    id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum SubscribeKind {
    Pubsub { pubsub: PubsubRequest },
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PubsubRequest {
    topic: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum HermesRequest {
    Subscribe { subscribe: SubscribeRequest },
    Unsubscribe { unsubscribe: UnsubscribeRequest },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reward {
    pub background_color: String,
    pub bits_cost: usize,
    pub cost: usize,
    pub channel_id: String,
    pub default_image: Option<Image>,
    pub global_cooldown: GlobalCooldown,
    pub id: String,
    pub image: Option<Image>,
    pub is_enabled: bool,
    pub is_in_stock: bool,
    pub is_paused: bool,
    pub is_sub_only: bool,
    pub is_user_input_required: bool,
    pub max_per_stream: Max,
    pub max_per_user_per_stream: Max,
    pub pricing_type: String,
    pub prompt: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedemptionUser {
    id: String,
    login: String,
    display_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Redemption {
    pub channel_id: String,
    pub id: String,
    pub redeemed_at: Timestamp,
    pub reward: Reward,
    pub status: String,
    pub user: RedemptionUser,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_input: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "kebab-case")]
pub enum PubsubEvent {
    RewardRedeemed {
        timestamp: Timestamp,
        redemption: Redemption,
    },
}

fn gen_id() -> String {
    let mut rng = rng();

    const CHARSET: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ-_";
    const COUNT: usize = CHARSET.len();

    let mut result = String::new();

    for _ in 0..=21 {
        let index = rng.random::<u8>() % COUNT as u8;
        result.push(CHARSET[index as usize] as char);
    }

    result
}

#[allow(dead_code)]
pub struct HermesServiceHandler {
    app: AppHandle,
    service_id: String,
    user_id: String,
    client: Weak<HermesClient>,
    subscriptions: RwLock<Vec<String>>,
    failed_subscriptions: RwLock<Vec<String>>,
    weak_self: Weak<HermesServiceHandler>,
}

impl HermesServiceHandler {
    pub fn new_shared(
        app: AppHandle,
        service_id: String,
        user_id: String,
        client: &Arc<HermesClient>,
    ) -> Arc<Self> {
        Arc::new_cyclic(move |weak| Self {
            app,
            service_id,
            user_id,
            client: Arc::downgrade(client),
            subscriptions: RwLock::new(vec![]),
            failed_subscriptions: RwLock::new(vec![]),
            weak_self: weak.clone(),
        })
    }

    #[allow(dead_code)]
    fn shared(&self) -> Arc<Self> {
        self.weak_self
            .upgrade()
            .expect("Should be able to upgrade from weak self")
    }

    fn client(&self) -> Arc<HermesClient> {
        self.client
            .upgrade()
            .expect("Should be able to upgrade client")
    }

    fn adapter(&self) -> Arc<TwitchServiceAdapter> {
        self.client().adapter.clone()
    }

    fn service_id(&self) -> String {
        self.service_id.clone()
    }

    async fn lock_write_subscriptions(&self) -> RwLockWriteGuard<'_, Vec<String>> {
        self.subscriptions.write().await
    }

    pub async fn accepts_subscription(&self, id: String) -> bool {
        self.subscriptions.read().await.contains(&id)
    }

    pub async fn resubscribe(&self) -> Result<()> {
        let mut subs = self.lock_write_subscriptions().await;
        subs.clear();
        drop(subs);

        self.subscribe().await
    }

    pub async fn subscribe(&self) -> Result<()> {
        let client = self.client();
        let websocket_tx = client.ensure_websocket().await?;

        let sub_id = gen_id();
        let frame = FlowOutFrame {
            id: gen_id(),
            timestamp: Local::now().to_rfc3339_opts(SecondsFormat::Millis, true),
            request: HermesRequest::Subscribe {
                subscribe: SubscribeRequest {
                    id: sub_id.clone(),
                    kind: SubscribeKind::Pubsub {
                        pubsub: PubsubRequest {
                            topic: format!("community-points-channel-v1.{}", self.user_id),
                        },
                    },
                },
            },
        };

        let json = serde_json::to_string(&frame)?;

        {
            let mut websocket_tx = websocket_tx.lock().await;
            websocket_tx
                .send(reqwest_websocket::Message::Text(json))
                .await?;
        }

        let mut subs = self.lock_write_subscriptions().await;
        subs.push(sub_id.clone());
        Ok(())
    }

    pub async fn unsubscribe(&self) -> Result<()> {
        let client = self.client();
        let mut websocket_tx = client.websocket_tx.write().await;
        let Some(websocket_tx) = websocket_tx.as_mut() else {
            return Ok(());
        };

        let subs = self.lock_write_subscriptions().await;
        for sub_id in &*subs {
            let request = FlowOutFrame {
                id: gen_id(),
                timestamp: Local::now().to_rfc3339_opts(SecondsFormat::Millis, true),
                request: HermesRequest::Unsubscribe {
                    unsubscribe: UnsubscribeRequest { id: sub_id.clone() },
                },
            };

            let json = serde_json::to_string(&request)?;
            let mut websocket_tx = websocket_tx.lock().await;
            websocket_tx
                .send(reqwest_websocket::Message::Text(json))
                .await?;
        }

        Ok(())
    }

    pub async fn handle_notification(&self, notification: NotificationContent) -> Result<()> {
        match notification {
            NotificationContent::Pubsub { pubsub } => {
                log::debug!("Pubsub: {:?}", pubsub);

                if let Ok(event) = serde_json::from_str::<PubsubEvent>(&pubsub) {
                    match event {
                        PubsubEvent::RewardRedeemed {
                            timestamp,
                            redemption,
                        } => {
                            let _ = self.handle_redemption(timestamp, redemption).await;
                        }
                    }
                } else {
                    log::error!("Cannot parse Hermes!");
                }
            }
            _ => {}
        }

        Ok(())
    }

    pub async fn handle_redemption(
        &self,
        timestamp: Timestamp,
        redemption: Redemption,
    ) -> Result<()> {
        log::debug!("--- Start processing redemption");
        let token = self.adapter().authenticate().await?;

        let payload_clone = redemption.clone();

        log::debug!("--- Getting chatter info: needs avatar");

        let chatter = self
            .adapter()
            .client
            .get_user_from_id(&redemption.user.id, &token)
            .await?
            .unwrap();

        let service = self
            .app
            .lock_prefs()
            .await
            .get_service_by_id(&self.service_id)
            .unwrap()
            .clone();

        log::debug!("--- Getting badge from previous comments");

        let comments = self.app.lock_comments().await;
        let badges = comments
            .iter()
            .rev()
            .filter(|c| c.id == self.service_id)
            .map(|c| c.data.common_data())
            .find(|c| c.user_id == format!("tw-{}", redemption.user.id.clone()))
            .map(|c| c.badges.clone())
            .unwrap_or_default();
        drop(comments);

        let renderers = if let Some(_) = redemption.user_input {
            let handler = self.adapter().get_handler(service.id.clone()).await;
            if let Some(handler) = handler {
                log::debug!("Waiting for the comment providing the renderer...");
                log::debug!(
                    "Redemption: user={}, reward={}",
                    redemption.user.id.clone(),
                    redemption.reward.id.clone()
                );
                handler
                    .wait_get_renderers_from_last_redemption(
                        format!("tw-{}", redemption.user.id.clone()),
                        redemption.reward.id.clone(),
                    )
                    .await
            } else {
                vec![]
            }
        } else {
            vec![]
        };

        let reward = &redemption.reward;

        let unit = if reward.bits_cost > 0 {
            RedeemableUnit::CheerBits
        } else {
            RedeemableUnit::ChannelPoints
        };

        let cost = if reward.bits_cost > 0 {
            reward.bits_cost
        } else {
            reward.cost
        };

        let notification = NotificationRenderer::Redeemable {
            unit,
            amount: cost as u64,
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

        log::debug!("--- Pushing redemption as comment event...");

        self.app
            .push_comment(Comment {
                id: service.id.clone(),
                url: service.url.clone(),
                color: service.color.clone(),
                data: CommentData::Twitch(TwitchCommentData {
                    base: CommonCommentData {
                        id: format!("tw-{}", redemption.id.as_str()),
                        user_id: format!("tw-{}", redemption.user.id.as_str()),
                        timestamp: timestamp.to_string(),
                        name: redemption.user.login.into(),
                        display_name: Some(redemption.user.display_name.into()),
                        profile_image: chatter.profile_image_url,
                        badges,
                        notification_renderers,
                        renderers,
                        ..Default::default()
                    },
                    origin: serde_json::to_string(&payload_clone).unwrap_or_default(),
                    reward: Some(RewardUnion::HermesReward(redemption.reward.clone())),
                    redemption: Some(RedemptionUnion::HermesReward(payload_clone)),
                    ..Default::default()
                }),
            })
            .await?;

        Ok(())
    }
}

#[allow(dead_code)]
pub struct HermesClient {
    app: AppHandle,
    adapter: Arc<TwitchServiceAdapter>,
    websocket_lock: Mutex<()>,
    websocket_tx: RwLock<Option<Arc<Mutex<SplitSink>>>>,
    http: reqwest::Client,

    handlers: RwLock<Vec<Arc<HermesServiceHandler>>>,

    /// Service ID -> Subscription ID lookup
    subscriptions: RwLock<HashMap<String, Vec<String>>>,

    weak_self: Weak<Self>,
}

type SplitSink =
    futures_util::stream::SplitSink<reqwest_websocket::WebSocket, reqwest_websocket::Message>;
type SplitStream = futures_util::stream::SplitStream<reqwest_websocket::WebSocket>;

impl HermesClient {
    pub fn new_shared(adapter: Arc<TwitchServiceAdapter>, app: AppHandle) -> Arc<Self> {
        Arc::new_cyclic(move |weak| Self {
            app,
            adapter,
            http: reqwest::Client::builder()
                .http1_only()
                .build()
                .expect("Failed to create HTTP client"),
            subscriptions: RwLock::new(HashMap::new()),
            websocket_lock: Mutex::new(()),
            websocket_tx: RwLock::new(None),
            handlers: RwLock::new(Vec::new()),
            weak_self: weak.clone(),
        })
    }

    fn shared(&self) -> Arc<Self> {
        self.weak_self
            .upgrade()
            .expect("Should be able to upgrade from weak self")
    }

    pub async fn ensure_websocket(&self) -> Result<Arc<Mutex<SplitSink>>> {
        let _lock = self.websocket_lock.lock().await;

        let websocket_tx = self.websocket_tx.read().await;
        if websocket_tx.is_some() {
            return Ok(websocket_tx.as_ref().unwrap().clone());
        }
        drop(websocket_tx);

        let ws = self
            .http
            .get("wss://hermes.twitch.tv/v1?clientId=kimne78kx3ncx6brgo4mv6wki5h1ko")
            .header("Origin", "https://www.twitch.tv")
            .upgrade()
            .send()
            .await?
            .into_websocket()
            .await?;

        let (tx, rx) = ws.split();

        let mut websocket_tx = self.websocket_tx.write().await;
        *websocket_tx = Some(Arc::new(Mutex::new(tx)));
        drop(websocket_tx);

        self.spawn_recv_task(rx);

        let websocket_tx = self.websocket_tx.read().await;
        Ok(websocket_tx.as_ref().unwrap().clone())
    }

    fn spawn_recv_task(&self, rx: SplitStream) {
        let shared = self.shared();
        tauri::async_runtime::spawn(async move {
            let _ = shared.run_recv_loop(rx).await;
        });
    }

    async fn resubscribe_all(&self) {
        let handlers = self.handlers.read().await;
        let cloned = handlers.clone();
        drop(handlers);

        for handler in cloned {
            let _ = handler.resubscribe().await;
        }
    }

    async fn run_recv_loop(&self, mut rx: SplitStream) -> Result<()> {
        let shared = self.shared();
        let _guard = DropGuard::new(move || {
            tauri::async_runtime::spawn(async move {
                let mut websocket_tx = shared.websocket_tx.write().await;
                *websocket_tx = None;
                tokio::time::sleep(Duration::from_secs(5)).await;
                Box::pin(shared.resubscribe_all()).await;
            });
        });

        let shared = self.shared();

        loop {
            let Some(message) = rx.try_next().await? else {
                log::error!("Cannot receive message from Hermes!");
                tokio::time::sleep(Duration::from_secs(2)).await;
                continue;
            };

            match message {
                reqwest_websocket::Message::Text(text) => {
                    let parsed = match serde_json::from_str::<FlowInFrame>(&text) {
                        Ok(parsed) => parsed,
                        Err(err) => {
                            log::error!("Cannot parse Hermes! {err:?}");
                            continue;
                        }
                    };

                    match parsed.event {
                        Event::Notification { notification } => {
                            log::debug!("Hermes notification: {notification:?}");
                            let _ = shared.dispatch_notification(notification).await?;
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }

    async fn dispatch_notification(&self, notification: Notification) -> Result<()> {
        let sub = notification.subscription.clone();
        let Some(handler) = self.get_handler_by_sub_id(sub.id.clone()).await else {
            log::debug!("No handler accepts this notification!");
            return Ok(());
        };

        handler.handle_notification(notification.content).await?;
        Ok(())
    }

    async fn get_handler_by_sub_id(&self, sub_id: String) -> Option<Arc<HermesServiceHandler>> {
        let handlers = self.handlers.read().await;
        log::debug!("Hermes handlers: {:?}", handlers.len());
        for handler in &*handlers {
            if handler.accepts_subscription(sub_id.clone()).await {
                return Some(handler.clone());
            }
        }

        None
    }

    async fn get_handler(&self, service_id: String) -> Option<Arc<HermesServiceHandler>> {
        let handlers = self.handlers.read().await;
        handlers
            .iter()
            .find(|h| h.service_id() == service_id)
            .map(|h| h.clone())
    }

    async fn ensure_handler(
        &self,
        service_id: String,
        user_id: String,
    ) -> Arc<HermesServiceHandler> {
        if let Some(handler) = self.get_handler(service_id.clone()).await {
            return handler;
        }

        let mut handlers = self.handlers.write().await;

        let handler = HermesServiceHandler::new_shared(
            self.app.clone(),
            service_id.clone(),
            user_id.clone(),
            &self.shared(),
        );

        handlers.push(handler.clone());
        handler
    }

    pub async fn unsubscribe(&self, service_id: String) -> Result<()> {
        if let Some(handler) = self.get_handler(service_id.clone()).await {
            let _ = handler.unsubscribe().await;
        }

        let mut handlers = self.handlers.write().await;
        handlers.retain(|h| h.service_id() != service_id);

        Ok(())
    }

    pub async fn subscribe(&self, service_id: String, user_id: String) -> Result<()> {
        let handler = self
            .ensure_handler(service_id.clone(), user_id.clone())
            .await;
        handler.subscribe().await?;
        Ok(())
    }
}
