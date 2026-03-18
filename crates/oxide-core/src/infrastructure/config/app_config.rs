//infrastructure/config/app_config.rs
// アプリケーション設定
// 2025/7/8

use crate::shared::config::DiscordConfig;

/// アプリケーション設定
#[derive(Clone, Debug)]
pub struct AppConfig {
    pub discord: DiscordConfig,
}

impl AppConfig {
    pub fn from_env() -> Self {
        Self {
            discord: DiscordConfig::from_env(),
        }
    }
}
