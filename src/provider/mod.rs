//! AI Provider 模块
//!
//! 定义 AI Provider trait 和实现

pub mod minimax;


use crate::error::Result;

/// AI Provider trait
/// 定义将自然语言转换为命令的接口
pub trait AIProvider: Send + Sync {
    /// 将自然语言转换为 Linux 命令
    async fn translate(&self, prompt: &str) -> Result<String>;

    /// 设置 API Key
    fn set_api_key(&mut self, key: &str);

    /// 设置 Group ID (Minimax 专用)
    fn set_group_id(&mut self, group_id: &str);
}

/// 命令转换请求
#[derive(Debug, Clone)]
pub struct TranslateRequest {
    /// 自然语言描述
    pub query: String,
    /// 上下文(可选)
    pub context: Option<String>,
}

/// 命令转换响应
#[derive(Debug, Clone)]
pub struct TranslateResponse {
    /// 生成的命令
    pub command: String,
    /// 原始响应
    pub raw_response: String,
}