use serde::Serialize;
use twitch_api::eventsub::channel::ChannelPointsCustomRewardRedemptionAddV1Payload;

use crate::comments::{Comment, CommentPlatform};

pub mod twitch;
pub mod youtube;

pub mod adapter;
pub mod commands;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "event", content = "data", rename_all = "camelCase")]
pub enum AppEvent {
    CommentCleared,
    CommentDeleted {
        id: String,
    },
    #[serde(rename_all = "camelCase")]
    StreamInfoUpdate {
        service: String,
        title: String,
        logged_in_as: Option<String>,
        live_since: Option<String>,
        viewer_count: Option<usize>,
        followers: Option<usize>,
        on_air: bool,
    },
    StreamInfoInvalidate {
        service: String,
    },
    CloseRequested,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "event", content = "data", rename_all = "camelCase")]
pub enum ServiceEvent {
    CommentCleared,
    CommentCreated(Comment),
    ServiceConnected {
        id: String,
    },
    PlatformDisconnected {
        platform: CommentPlatform,
    },
    ServiceDisconnected {
        id: String,
    },
    ServiceDeactivated {
        id: String,
    },
    RequiresSignIn {
        platform: CommentPlatform,
        code: Option<String>,
        url: String,
        expires_in: u64,
    },
}
