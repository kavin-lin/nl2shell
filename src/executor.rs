//! 命令执行器模块
//!
//!负责执行 Linux 命令并返回结果

use crate::config::ExecutionConfig;
use crate::error::{Nl2ShellError, Result};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command as AsyncCommand;
use tokio::time::timeout;

/// 命令执行器
pub struct Executor {
    config: ExecutionConfig,
}

impl Executor {
    /// 创建新的执行器
    pub fn new(config: ExecutionConfig) -> Self {
        Self { config }
    }

    /// 执行命令
    pub async fn execute(&self, command: &str) -> Result<CommandOutput> {
        let mut cmd = AsyncCommand::new("sh");
        cmd.arg("-c")
            .arg(command)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let timeout_duration = Duration::from_secs(self.config.timeout_seconds);

        let result = timeout(timeout_duration, async {
            let mut child = cmd.spawn().map_err(|e| {
                Nl2ShellError::ExecutionFailed(format!("无法启动命令: {}", e))
            })?;

            let stdout = child.stdout.take();
            let stderr = child.stderr.take();

            let mut stdout_output = String::new();
            let mut stderr_output = String::new();

            if let Some(stdout) = stdout {
                let mut reader = BufReader::new(stdout).lines();
                let mut lines = 0;
                while let Ok(Some(line)) = reader.next_line().await {
                    stdout_output.push_str(&line);
                    stdout_output.push('\n');
                    lines += 1;
                    if lines >= self.config.max_output_lines {
                        stdout_output.push_str("... (输出截断)\n");
                        break;
                    }
                }
            }

            if let Some(stderr) = stderr {
                let mut reader = BufReader::new(stderr).lines();
                let mut lines = 0;
                while let Ok(Some(line)) = reader.next_line().await {
                    stderr_output.push_str(&line);
                    stderr_output.push('\n');
                    lines += 1;
                    if lines >= self.config.max_output_lines {
                        stderr_output.push_str("... (输出截断)\n");
                        break;
                    }
                }
            }

            let status = child.wait().await.map_err(|e| {
                Nl2ShellError::ExecutionFailed(format!("命令执行失败: {}", e))
            })?;

            Ok(CommandOutput {
                stdout: stdout_output,
                stderr: stderr_output,
                exit_code: status.code().unwrap_or(-1),
                timed_out: false,
            })
        }).await;

        match result {
            Ok(Ok(output)) => Ok(output),
            Ok(Err(e)) => Err(e),
            Err(_) => Err(Nl2ShellError::Timeout),
        }
    }

    /// 模拟执行 (只返回命令,不实际执行)
    pub fn simulate(&self, command: &str) -> Result<CommandOutput> {
        Ok(CommandOutput {
            stdout: format!("[模拟模式] 命令: {}", command),
            stderr: String::new(),
            exit_code: 0,
            timed_out: false,
        })
    }

    /// 获取配置
    pub fn config(&self) -> &ExecutionConfig {
        &self.config
    }
}

/// 命令执行输出
#[derive(Debug, Clone)]
pub struct CommandOutput {
    /// 标准输出
    pub stdout: String,
    /// 标准错误
    pub stderr: String,
    /// 退出码
    pub exit_code: i32,
    /// 是否超时
    pub timed_out: bool,
}

impl CommandOutput {
    /// 检查是否成功
    pub fn is_success(&self) -> bool {
        self.exit_code == 0 && !self.timed_out
    }

    /// 格式化输出
    pub fn format(&self, use_color: bool) -> String {
        let mut output = String::new();

        if !self.stdout.is_empty() {
            output.push_str(&self.stdout);
            if !self.stderr.is_empty() {
                output.push('\n');
            }
        }

        if !self.stderr.is_empty() {
            if use_color {
                output.push_str("\x1b[31m"); // 红色
            }
            output.push_str(&self.stderr);
            if use_color {
                output.push_str("\x1b[0m"); // 重置颜色
            }
        }

        if self.exit_code != 0 && !self.timed_out {
            output.push_str(&format!("\n[进程退出,退出码: {}]", self.exit_code));
        }

        if self.timed_out {
            output.push_str("\n[执行超时]");
        }

        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_execute_simple_command() {
        let config = ExecutionConfig {
            timeout_seconds: 30,
            max_output_lines: 1000,
        };
        let executor = Executor::new(config);

        let result = executor.execute("echo 'hello world'").await;
        assert!(result.is_ok());
        let output = result.unwrap();
        assert!(output.is_success());
        assert!(output.stdout.contains("hello world"));
    }

    #[tokio::test]
    async fn test_execute_failing_command() {
        let config = ExecutionConfig {
            timeout_seconds: 30,
            max_output_lines: 1000,
        };
        let executor = Executor::new(config);

        let result = executor.execute("ls /nonexistent_directory_12345").await;
        assert!(result.is_ok());
        let output = result.unwrap();
        assert!(!output.is_success());
    }

    #[test]
    fn test_simulate_mode() {
        let config = ExecutionConfig {
            timeout_seconds: 30,
            max_output_lines: 1000,
        };
        let executor = Executor::new(config);

        let result = executor.simulate("ls -la");
        assert!(result.is_ok());
        let output = result.unwrap();
        assert!(output.is_success());
        assert!(output.stdout.contains("[模拟模式]"));
    }
}