use serde::Serialize;

use crate::comments::CommonCommentData;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct YouTubeCommentData {
    #[serde(flatten)]
    pub base: CommonCommentData,
}
