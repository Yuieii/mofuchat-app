pub mod onecomme;
mod v1;
mod v2;
mod v3;

use std::fs;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
pub use v3::*;

use eyre::Result;

#[derive(Default, Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
struct ConfigVersion {
    pub version: Option<usize>
}

const CURRENT_VERSION: usize = 3;

impl ConfigFile {
    pub fn migrate_json(json: &str, app: &AppHandle) -> Result<Self> {
        let version = serde_json::from_str::<ConfigVersion>(json)?;
        let mut version = version.version.unwrap_or(1);

        let mut json = json.to_string();

        if version != CURRENT_VERSION {
            let path = app.path().app_data_dir()?;
            let dir = path.clone();
            fs::create_dir_all(dir)?;

            let mut config_path = path.clone();
            config_path.push(&format!("config.{version}.json"));

            log::trace!("Saving config backup to {:?}", &config_path);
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
                    json = serde_json::to_string(&v2::ConfigFile::from(config))?;
                }
                _ => {
                    // Noop for unknown versions
                }
            }

            version += 1
        }

        let config = serde_json::from_str(&json)?;
        Ok(config)
    }
}