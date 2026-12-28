pub mod onecomme;

mod v1;
mod v2;
mod v3;
mod v4;
mod v5;

use std::fs;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
pub use v5::*;

use eyre::Result;

#[derive(Default, Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
struct ConfigVersion {
    pub version: Option<usize>,
}

const CURRENT_VERSION: usize = 5;

impl ConfigFile {
    pub fn migrate_json(json: &str, app: &AppHandle) -> Result<Self> {
        log::debug!("Current config version is {CURRENT_VERSION}");

        let version = serde_json::from_str::<ConfigVersion>(json)?;
        if let Some(version) = &version.version {
            log::debug!("Local saved config version is {version}");
        }

        let mut version = version.version.unwrap_or(1);
        let original_version = version;

        let mut json = json.to_string();

        if version != CURRENT_VERSION {
            let path = app.path().app_data_dir()?;
            let dir = path.clone();
            fs::create_dir_all(dir)?;

            let mut config_path = path.clone();
            config_path.push(&format!("config.{version}.json"));

            log::debug!("Saving config backup to {:?}", &config_path);
            fs::write(config_path, &json)?;
        }

        if version > CURRENT_VERSION {
            log::warn!("Attempting to read a newer version of config file!");
            log::warn!("Current version: {CURRENT_VERSION}, file version: {version}");
        }

        if version >= CURRENT_VERSION {
            let config = serde_json::from_str(&json)?;
            return Ok(config);
        }

        while version < CURRENT_VERSION {
            match version {
                version if version <= 1 => {
                    let config = serde_json::from_str::<v1::ConfigFile>(&json)?;
                    json = serde_json::to_string(&v2::ConfigFile::from(config))?;
                }
                2 => {
                    let mut config = serde_json::from_str::<v2::ConfigFile>(&json)?;
                    for service in &mut config.services {
                        if service.enabled {
                            service.write = true;
                        }
                    }
                    json = serde_json::to_string(&v3::ConfigFile::from(config))?;
                }
                3 => {
                    let config = serde_json::from_str::<v3::ConfigFile>(&json)?;
                    json = serde_json::to_string(&v4::ConfigFile::from(config))?;
                }
                4 => {
                    let config = serde_json::from_str::<v4::ConfigFile>(&json)?;
                    json = serde_json::to_string(&v5::ConfigFile::from(config))?;
                }
                _ => {
                    // Noop for unknown versions
                }
            }

            version += 1
        }

        let config = serde_json::from_str::<Self>(&json)?;
        if original_version != config.version {
            log::debug!("Config has been updated to version {}", config.version);
        }
        if config.version != CURRENT_VERSION {
            log::warn!("Config version is not keep up with current version!");
            log::warn!("Expected {CURRENT_VERSION}, found {}", config.version);
        }
        Ok(config)
    }
}
