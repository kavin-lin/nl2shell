//! 命令转换引擎
//!
//! 核心引擎,协调 AI Provider、验证器和执行器工作

use crate::config::Config;
use crate::error::Result;
use crate::executor::{CommandOutput, Executor};
use crate::provider::minimax::MinimaxProvider;
use crate::provider::AIProvider;
use crate::validator::{RiskLevel, Validator};
use std::sync::Arc;

/// 命令转换引擎
pub struct Engine {
    provider: Arc<MinimaxProvider>,
    validator: Arc<Validator>,
    executor: Arc<Executor>,
    config: Config,
}

impl Engine {
    /// 创建新的引擎
    pub fn new(config: Config) -> Self {
        let provider = MinimaxProvider::with_config(
            config.minimax_api_key(),
            config.providers.minimax.base_url.clone(),
            config.providers.minimax.model.clone(),
            config.providers.minimax.max_tokens,
        );

        Self {
            provider: Arc::new(provider),
            validator: Arc::new(Validator::new(config.security.clone())),
            executor: Arc::new(Executor::new(config.execution.clone())),
            config,
        }
    }

    /// 处理自然语言输入
    pub async fn process(&self, query: &str) -> Result<ProcessResult> {
        tracing::info!("处理查询: {}", query);

        // 1. 使用 AI 将自然语言转换为命令
        let command = self.provider.translate(query).await?;

        tracing::info!("转换结果: {}", command);

        // 2. 验证命令安全性
        self.validator.validate(&command)?;

        // 3.评估风险等级
        let risk_level = self.validator.risk_assess(&command);

        Ok(ProcessResult {
            query: query.to_string(),
            command,
            risk_level,
            output: None,
            success: true,
        })
    }

    /// 执行命令
    pub async fn execute(&self, command: &str) -> Result<CommandOutput> {
        // 验证命令安全性
        self.validator.validate(command)?;

        // 检查是否模拟模式
        if self.config.security.simulation_mode {
            return self.executor.simulate(command);
        }

        // 执行命令
        self.executor.execute(command).await
    }

    ///完整流程:转换并执行
    pub async fn process_and_execute(&self, query: &str) -> Result<ProcessResult> {
        // 1. 处理转换
        let mut result = self.process(query).await?;

        // 2. 执行命令
        if self.config.security.simulation_mode {
            result.output = Some(self.executor.simulate(&result.command)?);
        } else {
            result.output = Some(self.executor.execute(&result.command).await?);
        }

        Ok(result)
    }

    /// 风险评估
    pub fn assess_risk(&self, command: &str) -> RiskLevel {
        self.validator.risk_assess(command)
    }

    /// 检查命令是否安全
    pub fn is_safe(&self, command: &str) -> bool {
        self.validator.validate(command).is_ok()
    }
}

/// 处理结果
#[derive(Debug, Clone)]
pub struct ProcessResult {
    ///原始查询
    pub query: String,
    /// 转换后的命令
    pub command: String,
    /// 风险等级
    pub risk_level: RiskLevel,
    /// 执行输出
    pub output: Option<CommandOutput>,
    /// 是否成功
    pub success: bool,
}

impl ProcessResult {
    /// 格式化输出
    pub fn format_output(&self, use_color: bool) -> String {
        let mut output = String::new();

        output.push_str(&format!("查询: {}\n", self.query));
        output.push_str(&format!("命令: {}\n", self.command));
        output.push_str(&format!("风险: {}\n", self.risk_level));

        if let Some(ref cmd_output) = self.output {
            output.push_str("\n--- 执行输出 ---\n");
            output.push_str(&cmd_output.format(use_color));
        }

        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> Config {
        Config {
            general: crate::config::GeneralConfig {
                default_provider: "minimax".to_string(),
                default_model: "MiniMax-M1".to_string(),
                output_format: "terminal".to_string(),
                auto_confirm: false,
            },
            providers: crate::config::ProvidersConfig {
                minimax: crate::config::MinimaxConfig {
                    api_key: "test_key".to_string(),
                    base_url: "https://api.minimaxi.com/v1".to_string(),
                    model: "MiniMax-M1".to_string(),
                    max_tokens: 500,
                },
            },
            security: crate::config::SecurityConfig {
                enable_whitelist: true,
                enable_blacklist: true,
                allow_destructive: false,
                simulation_mode: true, // 使用模拟模式避免实际执行
            },
            execution: crate::config::ExecutionConfig {
                timeout_seconds: 30,
                max_output_lines: 1000,
            },
        }
    }

    #[test]
    fn test_engine_creation() {
        let config = test_config();
        let engine = Engine::new(config);
        assert!(engine.config.general.default_provider == "minimax");
    }

    #[test]
    fn test_risk_assessment() {
        let config = test_config();
        let engine = Engine::new(config);

        assert_eq!(engine.assess_risk("ls -la"), RiskLevel::Low);
        assert_eq!(engine.assess_risk("rm -rf /"), RiskLevel::Critical);
    }

    #[test]
    fn test_safety_check() {
        let config = test_config();
        let engine = Engine::new(config);

        assert!(engine.is_safe("ls -la"));
        assert!(!engine.is_safe("rm -rf /"));
    }
}