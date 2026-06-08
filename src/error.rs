//! 错误类型定义
//!
//! 定义了 NL2Shell 项目中可能出现的所有错误类型

/// NL2Shell 错误类型
#[derive(thiserror::Error, Debug)]
pub enum Nl2ShellError {
    /// AI API 调用失败
    #[error("E001: 无法连接到 AI 服务, 请检查网络或 API 配置 - {0}")]
    ApiError(String),

    /// AI 返回格式错误
    #[error("E002: AI 返回格式异常, 无法解析命令")]
    InvalidResponse(String),

    /// 命令被安全机制拦截
    #[error("E003: 该命令存在安全风险, 已拒绝执行 - {0}")]
    CommandBlocked(String),

    /// 命令执行失败
    #[error("E004: 命令执行失败 - {0}")]
    ExecutionFailed(String),

    /// 执行超时
    #[error("E005: 命令执行超时, 请检查目标服务状态")]
    Timeout,

    /// 权限不足
    #[error("E006: 权限不足, 部分命令可能无法执行")]
    PermissionDenied,

    /// 配置错误
    #[error("E007: 配置错误 - {0}")]
    ConfigError(String),

    /// IO 错误
    #[error("E008: IO 错误 - {0}")]
    IoError(#[from] std::io::Error),

    /// 请求错误
    #[error("E009: HTTP 请求错误 - {0}")]
    RequestError(#[from] reqwest::Error),
}

/// NL2Shell 结果类型
pub type Result<T> = std::result::Result<T, Nl2ShellError>;