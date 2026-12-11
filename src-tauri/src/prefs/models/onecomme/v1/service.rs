use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct RgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct ServiceOptions {
    
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Service {
    pub id: String,
    pub name: String,
    pub url: String,
    pub speech: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<ServiceOptions>,
    pub write: bool,
    pub enabled: bool,
    pub color: RgbColor,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<ServiceMeta>,
}

impl Default for Service {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: "#".into(),
            url: Default::default(),
            speech: false,
            options: None,
            write: true,
            enabled: false,
            color: Default::default(),
            meta: None,
        }
    }
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct ServiceMeta {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}