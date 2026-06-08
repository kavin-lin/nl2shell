//! CLI 模块
//!
//! 命令行接口定义和交互逻辑

use crate::config::Config;
use crate::engine::Engine;
use crate::error::Result;
use clap::{Parser, Subcommand};
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::io::{AsyncWriteExt, stdin, stdout};

/// NL2Shell 命令行参数
#[derive(Debug, Parser)]
#[command(
    name = "nl2shell",
    about = "将自然语言转换为 Linux 命令",
    version = "0.1.0"
)]
pub struct Cli {
    /// 自然语言查询
    #[command(subcommand)]
    pub command: Option<Commands>,

    /// 直接执行的查询
    #[arg(short, long)]
    pub query: Option<String>,

    /// 模拟模式,只显示命令不执行
    #[arg(short = 's', long)]
    pub simulate: bool,

    /// 执行前确认
    #[arg(short = 'c', long)]
    pub confirm: bool,

    /// 输出格式
    #[arg(short = 'o', long, default_value = "terminal")]
    pub output: String,

    /// 详细输出
    #[arg(short = 'v', long)]
    pub verbose: bool,

    /// 打开配置编辑器
    #[arg(long)]
    pub config: bool,
}

/// 子命令
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// 进入交互式模式
    Interactive {
        /// 执行前确认
        #[arg(short, long)]
        confirm: bool,
    },
    /// 配置命令
    Config {
        /// 显示当前配置
        #[arg(short, long)]
        show: bool,
        /// 重置配置
        #[arg(long)]
        reset: bool,
    },
}

/// CLI 交互器
pub struct CliRunner {
    engine: Arc<Engine>,
    config: Config,
}

impl CliRunner {
    /// 创建新的 CLI 运行器
    pub fn new(engine: Engine, config: Config) -> Self {
        Self {
            engine: Arc::new(engine),
            config,
        }
    }

    /// 运行交互式模式
    pub async fn run_repl(&self, confirm: bool) -> Result<()> {
        let mut stdout = stdout();
        let stdin = stdin();

        // 打印欢迎信息 (使用 ASCII 字符)
        stdout.write_all(b"+------------------------------------------------------+\n").await?;
        stdout.write_all(b"|  NL2Shell Interactive Mode                          |\n").await?;
        stdout.write_all(b"|  Input 'exit' to quit, 'help' for help             |\n").await?;
        stdout.write_all(b"+------------------------------------------------------+\n").await?;

        let mut lines = BufReader::new(stdin).lines();
        let mut history: Vec<String> = Vec::new();

        loop {
            stdout.write_all(b"nl2shell> ").await?;
            stdout.flush().await?;

            match lines.next_line().await {
                Ok(Some(line)) => {
                    let trimmed = line.trim();

                    if trimmed.is_empty() {
                        continue;
                    }

                    match trimmed {
                        "exit" | "quit" | "q" => {
                            stdout.write_all(b"Goodbye!\n").await?;
                            break;
                        }
                        "help" | "?" => {
                            self.print_help(&mut stdout).await?;
                        }
                        "history" | "hist" => {
                            for (i, cmd) in history.iter().enumerate() {
                                stdout.write_all(format!("{}: {}\n", i + 1, cmd).as_bytes()).await?;
                            }
                        }
                        _ => {
                            history.push(trimmed.to_string());
                            self.process_query(trimmed, confirm, &mut stdout).await?;
                        }
                    }
                }
                Ok(None) => break,
                Err(e) => {
                    stdout.write_all(format!("Error: {}\n", e).as_bytes()).await?;
                }
            }
        }

        Ok(())
    }

    /// 打印帮助信息
    async fn print_help(&self, stdout: &mut tokio::io::Stdout) -> tokio::io::Result<()> {
        let help_text = r#"
Available commands:
  exit, quit, q   - Exit interactive mode
  help, ?         - Show this help
  history, hist   - Show command history

Examples:
  nl2shell> View files in current directory
  nl2shell> Find log files containing error
  nl2shell> Kill all nginx processes
"#;
        stdout.write_all(help_text.as_bytes()).await?;
        Ok(())
    }

    /// 处理查询
    async fn process_query(
        &self,
        query: &str,
        confirm: bool,
        stdout: &mut tokio::io::Stdout,
    ) -> Result<()> {
        // 打印正在转换
        stdout.write_all(format!("[Converting...] \"{}\" -> ", query).as_bytes()).await?;
        stdout.flush().await?;

        match self.engine.process(query).await {
            Ok(result) => {
                // 打印转换后的命令
                stdout.write_all(format!("[{}]\n\n", result.command).as_bytes()).await?;
                stdout.flush().await?;

                // 如果需要确认
                if confirm {
                    stdout.write_all(b"Execute this command? (y/N): ").await?;
                    stdout.flush().await?;

                    let mut confirm_lines = BufReader::new(tokio::io::stdin()).lines();
                    match confirm_lines.next_line().await {
                        Ok(Some(answer)) if answer.to_lowercase() == "y" => {}
                        _ => {
                            stdout.write_all(b"Cancelled\n").await?;
                            return Ok(());
                        }
                    }
                }

                // 执行命令
                stdout.write_all(b"[Executing command]\n").await?;
                stdout.write_all(b"---\n").await?;
                stdout.flush().await?;

                match self.engine.execute(&result.command).await {
                    Ok(output) => {
                        stdout.write_all(output.stdout.as_bytes()).await?;
                        if !output.stderr.is_empty() {
                            stdout.write_all(b"[STDERR] ").await?;
                            stdout.write_all(output.stderr.as_bytes()).await?;
                        }
                        stdout.write_all(b"\n").await?;
                    }
                    Err(e) => {
                        stdout.write_all(format!("Execution failed: {}\n", e).as_bytes()).await?;
                    }
                }
            }
            Err(e) => {
                stdout.write_all(format!("Translation failed: {}\n", e).as_bytes()).await?;
            }
        }

        Ok(())
    }

    /// 处理单次查询
    pub async fn run_query(&self, query: &str) -> Result<()> {
        let result = self.engine.process_and_execute(query).await?;

        println!("\nQuery: {}", result.query);
        println!("Command: {}", result.command);
        println!("Risk: {}", result.risk_level);

        if let Some(output) = result.output {
            println!("\n--- Output ---");
            print!("{}", output.format(true));
        }

        Ok(())
    }

    /// 显示配置
    pub fn show_config(&self) {
        println!("Current config:");
        println!("  Provider: {}", self.config.general.default_provider);
        println!("  Model: {}", self.config.general.default_model);
        println!("  Output Format: {}", self.config.general.output_format);
        println!("  Simulation Mode: {}", self.config.security.simulation_mode);
        println!("  Whitelist: {}", self.config.security.enable_whitelist);
        println!("  Blacklist: {}", self.config.security.enable_blacklist);
        println!("  Timeout: {}s", self.config.execution.timeout_seconds);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_args_parsing() {
        let args = Cli::parse_from(["nl2shell", "--query", "View memory"]);
        assert_eq!(args.query, Some("View memory".to_string()));
    }

    #[test]
    fn test_simulate_mode() {
        let args = Cli::parse_from(["nl2shell", "--simulate", "--query", "ls"]);
        assert!(args.simulate);
    }
}