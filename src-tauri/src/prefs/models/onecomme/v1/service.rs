use serde::{Deserialize, Serialize};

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

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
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

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct ServiceMeta {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}