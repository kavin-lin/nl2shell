//! 配置管理模块
//!
//! 管理 NL2Shell 的配置文件加载和保存

use crate::error::{Nl2ShellError, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// 全局配置
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    #[serde(default)]
    pub general: GeneralConfig,
    #[serde(default)]
    pub providers: ProvidersConfig,
    #[serde(default)]
    pub security: SecurityConfig,
    #[serde(default)]
    pub execution: ExecutionConfig,
}

///通用配置
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct GeneralConfig {
    #[serde(default = "default_provider")]
    pub default_provider: String,
    #[serde(default = "default_model")]
    pub default_model: String,
    #[serde(default = "default_output_format")]
    pub output_format: String,
    #[serde(default)]
    pub auto_confirm: bool,
}

fn default_provider() -> String {
    "minimax".to_string()
}

fn default_model() -> String {
    "abab5.5-chat".to_string()
}

fn default_output_format() -> String {
    "terminal".to_string()
}

/// Providers 配置
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct ProvidersConfig {
    #[serde(default)]
    pub minimax: MinimaxConfig,
}

/// Minimax Provider 配置
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct MinimaxConfig {
    #[serde(default)]
    pub api_key: String,
    #[serde(default = "minimax_base_url")]
    pub base_url: String,
    #[serde(default = "default_model")]
    pub model: String,
    #[serde(default = "default_max_tokens")]
    pub max_tokens: u32,
}

fn minimax_base_url() -> String {
    "https://api.minimaxi.com/v1".to_string()
}

fn default_max_tokens() -> u32 {
    500
}

/// 安全配置
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct SecurityConfig {
    #[serde(default = "default_true")]
    pub enable_whitelist: bool,
    #[serde(default = "default_true")]
    pub enable_blacklist: bool,
    #[serde(default)]
    pub allow_destructive: bool,
    #[serde(default)]
    pub simulation_mode: bool,
}

fn default_true() -> bool {
    true
}

/// 执行配置
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct ExecutionConfig {
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,
    #[serde(default = "default_max_output_lines")]
    pub max_output_lines: usize,
}

fn default_timeout() -> u64 {
    30
}

fn default_max_output_lines() -> usize {
    1000
}

impl Default for Config {
    fn default() -> Self {
        Self {
            general: GeneralConfig {
                default_provider: default_provider(),
                default_model: default_model(),
                output_format: default_output_format(),
                auto_confirm: false,
            },
            providers: ProvidersConfig {
                minimax: MinimaxConfig {
                    api_key: String::new(),
                    base_url: minimax_base_url(),
                    model: default_model(),
                    max_tokens: default_max_tokens(),
                },
            },
            security: SecurityConfig {
                enable_whitelist: true,
                enable_blacklist: true,
                allow_destructive: false,
                simulation_mode: false,
            },
            execution: ExecutionConfig {
                timeout_seconds: default_timeout(),
                max_output_lines: default_max_output_lines(),
            },
        }
    }
}

impl Config {
    /// 从默认位置加载配置
    pub fn load() -> Result<Self> {
        let config_path = Self::config_path()?;

        if config_path.exists() {
            let content = fs::read_to_string(&config_path)?;
            let config: Config = toml::from_str(&content)
                .map_err(|e| Nl2ShellError::ConfigError(e.to_string()))?;
            Ok(config)
        } else {
            Ok(Config::default())
        }
    }

    /// 保存配置到默认位置
    pub fn save(&self) -> Result<()> {
        let config_path = Self::config_path()?;

        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = toml::to_string_pretty(self)
            .map_err(|e| Nl2ShellError::ConfigError(e.to_string()))?;
        fs::write(&config_path, content)?;

        Ok(())
    }

    /// 获取配置文件路径
    fn config_path() -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| Nl2ShellError::ConfigError("无法获取配置目录".to_string()))?;
        Ok(config_dir.join("nl2shell").join("config.toml"))
    }

    /// 获取 Minimax API Key (从环境变量或配置)
    pub fn minimax_api_key(&self) -> String {
        std::env::var("MINIMAX_API_KEY")
            .unwrap_or_else(|_| self.providers.minimax.api_key.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.general.default_provider, "minimax");
        assert_eq!(config.general.default_model, "abab5.5-chat");
    }
}