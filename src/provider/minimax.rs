//! Minimax AI Provider 实现
//!
//! 使用 Minimax API 将自然语言转换为 Linux 命令

use crate::error::{Nl2ShellError, Result};
use crate::provider::AIProvider;
use reqwest::Client;
use serde::{Deserialize, Serialize};

/// Minimax Provider
pub struct MinimaxProvider {
    api_key: String,
    base_url: String,
    model: String,
    max_tokens: u32,
    client: Client,
}

impl MinimaxProvider {
    /// 创建新的 Minimax Provider
    pub fn new() -> Self {
        Self {
            api_key: String::new(),
            base_url: "https://api.minimaxi.com/v1".to_string(),
            model: "MiniMax-M1".to_string(),
            max_tokens: 500,
            client: Client::new(),
        }
    }

    /// 创建 Minimax Provider (带配置)
    pub fn with_config(api_key: String, base_url: String, model: String, max_tokens: u32) -> Self {
        Self {
            api_key,
            base_url,
            model,
            max_tokens,
            client: Client::new(),
        }
    }
}

impl Default for MinimaxProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl AIProvider for MinimaxProvider {
    fn set_api_key(&mut self, key: &str) {
        self.api_key = key.to_string();
    }

    fn set_group_id(&mut self, _group_id: &str) {
        // Group ID 不再使用,保留接口兼容性
    }

    async fn translate(&self, prompt: &str) -> Result<String> {
        // 构建系统提示词
        let system_prompt = r#"你是一个 Linux 命令专家。你的任务是将用户的中文描述转换为精确的 Linux shell 命令。

规则：
1. 只输出命令本身，不要任何解释
2. 命令必须是有效的 Linux shell 命令
3. 如果命令危险或可能造成数据丢失，在命令前添加 #警告:
4. 保持命令简洁高效

示例：
输入："查看当前目录文件"
输出：ls -la

输入："查找包含 error 的日志文件"
输出：find . -name "*.log" -exec grep -l "error" {} \;

输入："杀掉所有 nginx 进程"
输出：pkill nginx
"#;

        let request = MinimaxRequest {
            model: &self.model,
            messages: &[
                Message {
                    role: "system",
                    name: Some("MiniMax AI"),
                    content: system_prompt,
                },
                Message {
                    role: "user",
                    name: Some("用户"),
                    content: prompt,
                },
            ],
        };

        let url = format!("{}/text/chatcompletion_v2", self.base_url);

        let response = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .map_err(|e| Nl2ShellError::ApiError(e.to_string()))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(Nl2ShellError::ApiError(format!("API 请求失败: {} - {}", status, body)));
        }

        let body_text = response.text().await.map_err(|e| Nl2ShellError::InvalidResponse(e.to_string()))?;
        
        // Debug:打印 API 响应
        tracing::debug!("API response: {}", body_text);
        
        let api_response: MinimaxResponse = serde_json::from_str(&body_text)
            .map_err(|e| Nl2ShellError::InvalidResponse(format!("JSON解析失败: {} - body: {}", e, body_text)))?;

        // 提取命令
        let command = api_response
            .choices
            .first()
            .and_then(|c| c.message.content.as_deref())
            .ok_or_else(|| Nl2ShellError::InvalidResponse("响应为空".to_string()))?
            .trim()
            .to_string();

        Ok(command)
    }
}

/// Minimax API 请求
#[derive(Debug, Serialize)]
struct MinimaxRequest<'a> {
    model: &'a str,
    messages: &'a [Message<'a>],
}

///消息结构
#[derive(Debug, Serialize)]
struct Message<'a> {
    role: &'a str,
    name: Option<&'a str>,
    content: &'a str,
}

/// Minimax API 响应
#[derive(Debug, Deserialize)]
struct MinimaxResponse {
    choices: Vec<Choice>,
}

/// 选择项
#[derive(Debug, Deserialize)]
struct Choice {
    message: ChoiceMessage,
}

/// 消息内容
#[derive(Debug, Deserialize)]
struct ChoiceMessage {
    content: Option<String>,
}

/// 命令执行结果
#[derive(Debug, Clone)]
pub struct CommandResult {
    /// 标准输出
    pub stdout: String,
    /// 标准错误
    pub stderr: String,
    /// 退出码
    pub exit_code: i32,
    /// 是否超时
    pub timed_out: bool,
}

impl CommandResult {
    /// 检查命令是否成功执行
    pub fn is_success(&self) -> bool {
        self.exit_code == 0 && !self.timed_out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_provider_creation() {
        let provider = MinimaxProvider::new();
        assert_eq!(provider.model, "MiniMax-M1");
        assert_eq!(provider.base_url, "https://api.minimaxi.com/v1");
    }
}