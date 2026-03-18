// shared/config/discord_config.rs
// Discord通知設定（Shared に配置して Infrastructure への逆依存を解消）

use std::time::Duration;

/// Discord通知設定
#[derive(Clone, Debug)]
pub struct DiscordConfig {
    pub webhook_url: String,
    pub server_name: String,
    pub enabled: bool,
    pub timeout: Duration,
}

impl DiscordConfig {
    pub fn from_env() -> Self {
        Self {
            webhook_url: std::env::var("DISCORD_WEBHOOK_URL").unwrap_or_default(),
            server_name: std::env::var("DISCORD_SERVER_NAME")
                .unwrap_or_else(|_| "Oxide Dev Alerts".to_string()),
            enabled: std::env::var("DISCORD_ENABLED")
                .unwrap_or_else(|_| "false".to_string())
                .to_lowercase()
                == "true",
            timeout: Duration::from_secs(
                std::env::var("DISCORD_TIMEOUT")
                    .unwrap_or_else(|_| "5".to_string())
                    .parse()
                    .unwrap_or(5),
            ),
        }
    }
}
