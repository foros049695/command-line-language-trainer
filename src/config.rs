use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub session_size: usize,
    pub database_path: Option<PathBuf>,
    pub default_mode: String,
    pub typo_tolerance: bool,
    pub show_phonetic: bool,
    pub auto_online_lookup: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            session_size: 20,
            database_path: None,
            default_mode: "pt_to_en".to_string(),
            typo_tolerance: true,
            show_phonetic: true,
            auto_online_lookup: true,
        }
    }
}

impl Config {
    pub fn config_path() -> PathBuf {
        if let Some(mut path) = dirs::config_dir() {
            path.push("clt");
            path.push("config.toml");
            path
        } else {
            PathBuf::from("clt_config.toml")
        }
    }

    pub fn default_db_path() -> PathBuf {
        if let Some(mut path) = dirs::data_dir() {
            path.push("clt");
            std::fs::create_dir_all(&path).ok();
            path.push("trainer.db");
            path
        } else {
            PathBuf::from("trainer.db")
        }
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if path.exists() {
            if let Ok(content) = std::fs::read_to_string(&path) {
                if let Ok(cfg) = toml::from_str(&content) {
                    return cfg;
                }
            }
        }
        let default_cfg = Self::default();
        let _ = default_cfg.save();
        default_cfg
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }
}
