//! OneComme-compatible web server.

use std::{
    collections::VecDeque,
    net::{Ipv4Addr, SocketAddr, SocketAddrV4},
    sync::{Arc, Weak},
};

use crate::{
    comments::Comment,
    services::{AppEvent, ServiceEvent},
    state::ManagerExt,
};
use axum::extract::ConnectInfo;
use axum::{
    Json, Router,
    extract::{
        State,
        ws::{Message, Utf8Bytes, WebSocket, WebSocketUpgrade},
    },
    response::IntoResponse,
    routing,
};
use eyre::Result;
use serde::Serialize;
use tauri::{AppHandle, Manager};
use tokio::{fs, sync::Mutex};
use tower_http::services::ServeDir;

// - MARK: Data structure

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubMessageDeleteEntry {
    pub id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubMessageConnectedPayload {
    pub comments: VecDeque<Comment>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubMessageCommentsPayload {
    pub comments: Vec<Comment>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
pub enum SubMessage {
    Connected(SubMessageConnectedPayload),
    Deleted(Vec<SubMessageDeleteEntry>),
    Clear(()),
    Comments(SubMessageCommentsPayload),
}

// - MARK: Server

#[derive(Debug)]
pub struct Server {
    app: AppHandle,
    port: Mutex<Option<u16>>,
    weak_self: Weak<Self>,
}

impl Server {
    pub fn new_shared(app: AppHandle) -> Arc<Self> {
        Arc::new_cyclic(|weak| Server {
            app,
            port: Mutex::new(None),
            weak_self: weak.clone(),
        })
    }

    pub fn shared(&self) -> Arc<Self> {
        self.weak_self
            .upgrade()
            .expect("Shoule be able to upgrade from weak self")
    }

    pub async fn port(&self) -> Option<u16> {
        let lock = self.port.lock().await;
        lock.clone()
    }

    pub async fn run(&self) -> Result<()> {
        let mut templates_dir = self.app.path().app_data_dir().unwrap();
        templates_dir.push("templates");
        fs::create_dir_all(templates_dir.clone()).await?;

        let router = Router::new()
            .route("/sub", routing::any(ws_handler))
            .route("/api/comments", routing::get(get_comments))
            .nest_service("/templates", ServeDir::new(templates_dir))
            .with_state(self.shared());

        let mut port = 11180;

        let listener = loop {
            let Ok(listener) =
                tokio::net::TcpListener::bind(SocketAddrV4::new(Ipv4Addr::new(0, 0, 0, 0), port))
                    .await
            else {
                port += 1;
                continue;
            };

            let mut lock = self.port.lock().await;
            *lock = Some(port);
            break listener;
        };

        log::info!("OneComme-compatible server is running on {listener:?}");

        axum::serve(
            listener,
            router.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await?;

        // Basically unreachable
        Ok(())
    }
}

async fn get_comments(State(server): State<Arc<Server>>) -> Json<VecDeque<Comment>> {
    Json(server.app.lock_comments().await.clone())
}

async fn ws_handler(
    State(server): State<Arc<Server>>,
    ws: WebSocketUpgrade,
    connect_info: ConnectInfo<SocketAddr>,
) -> impl IntoResponse {
    ws.on_upgrade(async move |socket| {
        let _ = handle_socket(server, socket, connect_info).await;
    })
}

async fn handle_event(server: Arc<Server>, socket: &mut WebSocket, event: AppEvent) -> Result<()> {
    match event {
        AppEvent::CommentDeleted { id } => {
            let json =
                serde_json::to_string(&SubMessage::Deleted(vec![SubMessageDeleteEntry { id }]))?;
            socket.send(Message::Text(json.into())).await?;
        }

        AppEvent::CommentCleared => {
            let json = serde_json::to_string(&SubMessage::Clear(()))?;
            socket.send(Message::Text(json.into())).await?;
        }
        _ => {}
    };

    Ok(())
}

async fn handle_service_event(
    server: Arc<Server>,
    socket: &mut WebSocket,
    event: ServiceEvent,
) -> Result<()> {
    match event {
        ServiceEvent::CommentCreated(comment) => {
            let prefs = server.app.lock_prefs().await;
            let config = &prefs.config.config;

            if let Some(twitch) = comment.data.try_as_twitch() {
                if let Some(source_room) = &twitch.source_room {
                    if !source_room.is_own && !config.platform.twitch.shared_chat_export_foreign_comment {
                        return Ok(());
                    }
                }

                if twitch.redemption.is_some() {
                    if !config.platform.twitch.export_channel_point_message {
                        return Ok(());
                    }
                }
            }

            drop(prefs);

            let json = serde_json::to_string(&&SubMessage::Comments(SubMessageCommentsPayload {
                comments: vec![comment],
            }))?;

            socket.send(Message::Text(json.into())).await?;
        }

        _ => {}
    };

    Ok(())
}

async fn handle_socket(
    server: Arc<Server>,
    mut socket: WebSocket,
    connect_info: ConnectInfo<SocketAddr>,
) -> Result<()> {
    let mut event_rx = server.app.event_tx().subscribe();
    let mut service_rx = server.app.service_tx().subscribe();

    log::debug!("Sending connected payload to {:?}", connect_info.0);

    let connected = serde_json::to_string(&SubMessage::Connected(SubMessageConnectedPayload {
        comments: server.app.lock_comments().await.clone(),
    }))?;
    socket.send(Message::Text(connected.into())).await?;

    loop {
        tokio::select! {
            message = socket.recv() => {
                if message.is_none() {
                    log::debug!("Received close message from {:?}", connect_info.0);
                    return Ok(());
                }
            }
            event = event_rx.recv() => {
                let event = event?;
                handle_event(server.clone(), &mut socket, event).await?;
            }
            service = service_rx.recv() => {
                let service = service?;
                handle_service_event(server.clone(), &mut socket, service).await?;
            }
        }
    }
}
