use std::{
    sync::{Arc, Weak},
    time::Duration,
};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use eyre::{OptionExt, Result};
use tauri::{AppHandle, async_runtime::JoinHandle};
use tokio::sync::{Mutex, RwLock};
use url::Url;
use youtube_chat::{
    item::{ChatItem, MessageItem},
    live_chat::{
        InvokeOnChat, InvokeOnEnd, InvokeOnError, InvokeOnStart, LiveChatClient,
        LiveChatClientBuilder,
    },
};

use crate::{
    comments::{
        Comment, CommentData, CommentRenderer, CommonCommentData, UserBadge, youtube::YouTubeCommentData,
    }, prefs::Service, services::{ServiceEvent, adapter::ServiceAdapter}, state::ManagerExt,
};

#[async_trait]
trait ErasedLiveChatClient {
    async fn start(&mut self) -> Result<()>;
    async fn execute(&mut self);
    async fn stop(&mut self) -> Result<()>;
}

#[async_trait]
impl<SF, ENF, CF, ERF> ErasedLiveChatClient for LiveChatClient<SF, ENF, CF, ERF>
where
    SF: InvokeOnStart + Send,
    ENF: InvokeOnEnd + Send,
    CF: InvokeOnChat + Send,
    ERF: InvokeOnError + Send,
{
    async fn start(&mut self) -> Result<()> {
        self.start().await.ok().ok_or_eyre("error")?;
        Ok(())
    }

    async fn execute(&mut self) {
        self.execute().await
    }

    async fn stop(&mut self) -> Result<()> {
        self.stop().await.ok().ok_or_eyre("error")?;
        Ok(())
    }
}

#[derive(Clone)]
struct LiveChatClientBox {
    inner: Arc<Mutex<Box<dyn ErasedLiveChatClient + Send>>>,
}

impl LiveChatClientBox {
    pub fn new<E: ErasedLiveChatClient + Send + 'static>(inner: E) -> Self {
        Self {
            inner: Arc::new(Mutex::new(Box::new(inner))),
        }
    }

    pub async fn start(&self) -> Result<()> {
        let mut lock = self.inner.lock().await;
        lock.start().await
    }

    pub async fn execute(&self) {
        let mut lock = self.inner.lock().await;
        lock.execute().await;
    }

    pub async fn stop(&self) -> Result<()> {
        let mut lock = self.inner.lock().await;
        lock.stop().await
    }
}

pub struct YouTubeServiceHandler {
    client: Mutex<Option<LiveChatClientBox>>,
    service_id: String,
    join_handle: Mutex<Option<JoinHandle<()>>>,
    is_enabled: RwLock<Option<DateTime<Utc>>>,
    weak_adapter: Weak<YouTubeServiceAdapter>,
    weak_self: Weak<Self>,
}

unsafe impl Send for YouTubeServiceAdapter {}
unsafe impl Sync for YouTubeServiceAdapter {}

impl YouTubeServiceHandler {
    pub fn new_shared(adapter: Weak<YouTubeServiceAdapter>, service_id: String) -> Arc<Self> {
        Arc::new_cyclic(|weak| Self {
            client: Mutex::new(None),
            service_id,
            join_handle: Mutex::new(None),
            is_enabled: RwLock::new(None),
            weak_adapter: adapter,
            weak_self: weak.clone(),
        })
    }

    pub fn shared(&self) -> Arc<Self> {
        self.weak_self.upgrade().expect("Upgrading from self weak")
    }

    pub fn adapter(&self) -> Arc<YouTubeServiceAdapter> {
        self.weak_adapter
            .upgrade()
            .expect("Upgrading from weak YouTubeServiceAdapter")
    }

    fn app_handle(&self) -> AppHandle {
        self.adapter().app.clone()
    }

    pub async fn start(&self) {
        let id = &self.service_id;
        let service = self
            .app_handle()
            .app_state()
            .config(move |p| p.get_service_by_id(id).unwrap())
            .await;

        let client = LiveChatClientBuilder::new().url(&service.url).unwrap();

        let shared = self.shared();
        let client = client.on_chat(move |item| {
            let shared = shared.clone();
            tauri::async_runtime::spawn(async move {
                shared.handle_item(item).await;
            });
        });

        let shared = self.shared();
        let client = client.on_start(move |_| {
            let _ = shared
                .app_handle()
                .service_tx()
                .send(ServiceEvent::ServiceConnected {
                    id: shared.service_id.clone(),
                });
        });

        let shared = self.shared();
        let client = client.on_end(move || {
            let _ = shared
                .app_handle()
                .service_tx()
                .send(ServiceEvent::ServiceDeactivated {
                    id: shared.service_id.clone(),
                });
        });

        let client = LiveChatClientBox::new(client.build());
        let _ = client.start().await;

        let mut lock = self.is_enabled.write().await;
        *lock = Some(Utc::now());
        drop(lock);

        let mut lock = self.join_handle.lock().await;
        let client_clone = client.clone();
        let shared = self.shared();
        *lock = Some(tauri::async_runtime::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(1000));
            loop {
                let enabled = shared.is_enabled.read().await;
                if enabled.is_none() {
                    break;
                }
                drop(enabled);

                interval.tick().await;
                client_clone.execute().await;
            }
        }));
        drop(lock);

        let mut lock = self.client.lock().await;
        *lock = Some(client);
    }

    pub async fn stop(&self) {
        let mut lock = self.is_enabled.write().await;
        *lock = None;
        drop(lock);

        let mut lock = self.join_handle.lock().await;
        if let Some(handle) = &mut *lock {
            let _ = handle.await;
        }

        let mut lock = self.client.lock().await;
        if let Some(client) = &mut *lock {
            let _ = client.stop().await;
        }
    }

    async fn handle_item(&self, item: ChatItem) {
        let lock = self.is_enabled.read().await;
        let Some(start_time) = &*lock else {
            return;
        };

        if let Some(time) = item.timestamp
            && &time < start_time
        {
            return;
        }

        drop(lock);

        log::debug!("YouTube chat item debug: {:?}", item);

        let service = self
            .app_handle()
            .lock_prefs()
            .await
            .get_service_by_id(&self.service_id)
            .unwrap()
            .clone();

        if item.superchat.is_some() {
            log::debug!("Superchat ChatItem: {item:?}");
        }

        let renderers: Vec<_> = item
            .message
            .iter()
            .map(|message| match message {
                MessageItem::Text(text) => vec![CommentRenderer::Text {
                    content: text.clone(),
                }],
                MessageItem::Emoji(emote) => emote
                    .image_item
                    .iter()
                    .map(|i| CommentRenderer::Emote {
                        name: i.alt.clone().unwrap_or_default(),
                        url: {
                            let mut url = i.url.clone();
                            url = url.replace("w24-h24", "w72-h72");
                            url
                        },
                    })
                    .collect(),

                #[allow(unreachable_patterns)]
                _ => vec![CommentRenderer::Text {
                    content: format!("{message:?}"),
                }],
            })
            .flatten()
            .collect();

        let badges: Vec<_> = item.author.badge
            .iter()
            .cloned()
            .map(|b| UserBadge {
                url: b.thumbnail.url,
                label: b.label
            })
            .collect();

        let _ = self
            .push_comment(Comment {
                id: service.id.clone(),
                url: service.url.clone(),
                color: service.color.clone(),
                data: CommentData::YouTube(YouTubeCommentData {
                    base: CommonCommentData {
                        id: format!("yt-{}", item.id.clone()),
                        user_id: format!("yt-{}", item.author.channel_id.clone()),
                        name: item.author.name.clone().unwrap_or_default(),
                        display_name: item.author.name.clone(),
                        profile_image: item.author.thumbnail.map(|i| i.url),
                        timestamp: item
                            .timestamp
                            .unwrap_or_else(|| Utc::now())
                            .to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
                        renderers,
                        badges,
                        ..Default::default()
                    },
                }),
            })
            .await;
    }

    async fn push_comment(&self, mut comment: Comment) -> Result<()> {
        let app = self.app_handle();
        let prefs = app.lock_prefs().await;
        let config = prefs.config.config.clone();
        drop(prefs);

        if config.platform.youtube.cut_handle_at {
            if comment.data.name.starts_with("@") {
                comment.data.name.remove(0);
            }

            if let Some(name) = &mut comment.data.display_name
                && name.starts_with("@")
            {
                name.remove(0);
            }
        }

        self.app_handle().push_comment(comment.clone()).await?;
        self.app_handle().export_comment(comment).await
    }
}

pub struct YouTubeServiceAdapter {
    app: AppHandle,
    handlers: RwLock<Vec<Arc<YouTubeServiceHandler>>>,
    weak_self: Weak<Self>,
}

impl YouTubeServiceAdapter {
    pub fn new_shared(app: AppHandle) -> Arc<Self> {
        Arc::new_cyclic(move |weak| Self {
            app,
            handlers: RwLock::new(vec![]),
            weak_self: weak.clone(),
        })
    }

    pub fn shared(&self) -> Arc<Self> {
        self.weak_self.upgrade().expect("Upgrading from self weak")
    }

    async fn get_handler(&self, service_id: String) -> Option<Arc<YouTubeServiceHandler>> {
        let handlers = self.handlers.read().await;
        handlers
            .iter()
            .find(|h| h.service_id == service_id)
            .map(|h| h.clone())
    }

    async fn ensure_handler(&self, service_id: String) -> Result<Arc<YouTubeServiceHandler>> {
        if let Some(handler) = self.get_handler(service_id.clone()).await {
            return Ok(handler);
        }

        let mut handlers = self.handlers.write().await;

        let handler = YouTubeServiceHandler::new_shared(self.weak_self.clone(), service_id.clone());
        handlers.push(handler.clone());
        drop(handlers);

        Ok(handler)
    }

    pub async fn subscribe(&self, service_id: String) -> Result<()> {
        let handler = self.ensure_handler(service_id.clone()).await?;
        handler.start().await;
        Ok(())
    }

    pub async fn unsubscribe(&self, service_id: String) -> Result<()> {
        if let Some(handler) = self.get_handler(service_id.clone()).await {
            handler.stop().await;
        }

        let mut handlers = self.handlers.write().await;
        handlers.retain(|h| h.service_id != service_id);

        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum UrlKind {
    ChannelId(String),
    LiveId(String),
}

fn extract_url(url: &str) -> Option<UrlKind> {
    let url = Url::parse(url).ok()?;

    if url.scheme() != "https" {
        return None;
    }

    if url.host_str() != Some("youtube.com") && url.host_str() != Some("www.youtube.com") {
        return None;
    }

    let paths = url.path_segments().map(|c| c.collect::<Vec<_>>())?;

    let mut paths = paths.iter().cloned();
    let route = paths.next()?;

    match route {
        "watch" => {
            let query = url.query_pairs().find(|p| p.0 == "v")?;
            Some(UrlKind::LiveId(query.1.to_string()))
        }

        "channel" => {
            let channel_id = paths.next()?;
            if channel_id.trim().is_empty() {
                return None;
            }

            let subroute = paths.next()?;
            if subroute != "live" {
                return None;
            }

            Some(UrlKind::ChannelId(channel_id.to_string()))
        }

        _ => None,
    }
}

#[async_trait]
impl ServiceAdapter for YouTubeServiceAdapter {
    async fn can_handle(&self, service: &Service) -> bool {
        extract_url(&service.url).is_some()
    }

    async fn can_activate(&self, _service: &Service) -> bool {
        true
    }

    async fn run(&self, service_id: String) -> Result<()> {
        self.subscribe(service_id).await
    }

    async fn dispose(&self, service_id: String) -> Result<()> {
        self.unsubscribe(service_id).await
    }

    async fn terminate(&self) {}
}
