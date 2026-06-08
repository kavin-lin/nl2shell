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

/// ANSI 颜色代码
mod colors {
    pub const RESET: &str = "\x1b[0m";
    pub const BOLD: &str = "\x1b[1m";
    pub const DIM: &str = "\x1b[2m";
    
    // 前景色
    pub const BLACK: &str = "\x1b[30m";
    pub const RED: &str = "\x1b[31m";
    pub const GREEN: &str = "\x1b[32m";
    pub const YELLOW: &str = "\x1b[33m";
    pub const BLUE: &str = "\x1b[34m";
    pub const MAGENTA: &str = "\x1b[35m";
    pub const CYAN: &str = "\x1b[36m";
    pub const WHITE: &str = "\x1b[37m";
    
    // 亮色前景
    pub const BRIGHT_RED: &str = "\x1b[91m";
    pub const BRIGHT_GREEN: &str = "\x1b[92m";
    pub const BRIGHT_YELLOW: &str = "\x1b[93m";
    pub const BRIGHT_BLUE: &str = "\x1b[94m";
    pub const BRIGHT_MAGENTA: &str = "\x1b[95m";
    pub const BRIGHT_CYAN: &str = "\x1b[96m";
    pub const BRIGHT_WHITE: &str = "\x1b[97m";
}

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
        stdout.write_all(format!("{}┌─────────────────────────────────────────────────────────────┐\n", colors::CYAN).as_bytes()).await?;
        stdout.write_all(format!("{}│  NL2Shell Interactive Mode                                │\n", colors::CYAN).as_bytes()).await?;
        stdout.write_all(format!("{}│  Input 'exit' to quit, 'help' for help                   │\n", colors::CYAN).as_bytes()).await?;
        stdout.write_all(format!("{}└─────────────────────────────────────────────────────────────┘\n{}", colors::CYAN, colors::RESET).as_bytes()).await?;

        let mut lines = BufReader::new(stdin).lines();
        let mut history: Vec<String> = Vec::new();

        loop {
            // 获取当前路径并显示
            let current_dir = std::env::current_dir()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|_| "?".to_string());
            
            // 使用绿色提示符，显示 nl2shell 和当前路径
            //格式: [nl2shell /path/to/dir]>
            let prompt = format!(
                "{}[{}nl2shell{} {}{}{}]{}> {} ",
                colors::DIM,
                colors::BRIGHT_GREEN,
                colors::DIM,
                colors::CYAN,
                current_dir,
                colors::RESET,
                colors::DIM,
                colors::RESET
            );
            stdout.write_all(prompt.as_bytes()).await?;
            stdout.flush().await?;

            match lines.next_line().await {
                Ok(Some(line)) => {
                    let trimmed = line.trim();

                    if trimmed.is_empty() {
                        continue;
                    }

                    match trimmed {
                        "exit" | "quit" | "q" => {
                            stdout.write_all(format!("{}Goodbye!{}\n", colors::CYAN, colors::RESET).as_bytes()).await?;
                            break;
                        }
                        "help" | "?" => {
                            self.print_help(&mut stdout).await?;
                        }
                        "history" | "hist" => {
                            for (i, cmd) in history.iter().enumerate() {
                                stdout.write_all(format!("{}{}:{} {}\n", colors::DIM, i + 1, colors::RESET, cmd).as_bytes()).await?;
                            }
                        }
                        _ if trimmed.starts_with("cd ") => {
                            // 处理 cd 命令
                            let path = trimmed.trim_start_matches("cd ").trim();
                            if path.is_empty() {
                                // cd 到 home目录
                                if let Some(home) = dirs::home_dir() {
                                    match std::env::set_current_dir(&home) {
                                        Ok(_) => {
                                            stdout.write_all(format!("{}Changed directory to ~{}\n", colors::BRIGHT_GREEN, colors::RESET).as_bytes()).await?;
                                        }
                                        Err(e) => {
                                            stdout.write_all(format!("{}❌ Failed to change directory: {}{}\n", colors::BRIGHT_RED, colors::RESET, e).as_bytes()).await?;
                                        }
                                    }
                                }
                            } else {
                                match std::env::set_current_dir(path) {
                                    Ok(_) => {
                                        let new_dir = std::env::current_dir()
                                            .map(|p| p.to_string_lossy().to_string())
                                            .unwrap_or_else(|_| "?".to_string());
                                        stdout.write_all(format!("{}Changed directory to {}{}\n", colors::BRIGHT_GREEN, new_dir, colors::RESET).as_bytes()).await?;
                                    }
                                    Err(e) => {
                                        stdout.write_all(format!("{}❌ Failed to change directory: {}{}\n", colors::BRIGHT_RED, colors::RESET, e).as_bytes()).await?;
                                    }
                                }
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
                    stdout.write_all(format!("{}Error: {}{}\n", colors::BRIGHT_RED, colors::RESET, e).as_bytes()).await?;
                }
            }
        }

        Ok(())
    }

    /// 打印帮助信息
    async fn print_help(&self, stdout: &mut tokio::io::Stdout) -> tokio::io::Result<()> {
        let help_text = format!(
            r#"
{0}Available commands:{1}
  {2}exit{1}, {2}quit{1}, {2}q{1}   - Exit interactive mode
  {2}help{1}, {2}?{1} - Show this help
  {2}history{1}, {2}hist{1} - Show command history
  {2}cd <path>{1} - Change directory

{0}Examples:{1}
  nl2shell> View files in current directory
  nl2shell> Find log files containing error
  nl2shell> Kill all nginx processes
"#,
            colors::BOLD, colors::RESET, colors::BRIGHT_GREEN
        );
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
        // 打印正在转换 (黄色提示)
        stdout.write_all(format!("{}🔄 Converting...{} ", colors::BRIGHT_YELLOW, colors::RESET).as_bytes()).await?;
        stdout.write_all(format!("\"{}\" -> ", query).as_bytes()).await?;
        stdout.flush().await?;

        match self.engine.process(query).await {
            Ok(result) => {
                // 打印转换后的命令 (绿色)
                stdout.write_all(format!("{}───────────────────────────────\n", colors::DIM).as_bytes()).await?;
                stdout.write_all(format!("{}命令:{} {}{}{}\n", 
                    colors::BOLD, colors::RESET, 
                    colors::BRIGHT_GREEN, result.command, colors::RESET
                ).as_bytes()).await?;
                stdout.write_all(format!("{}风险:{} {}low{}\n", 
                    colors::DIM, colors::RESET,
                    colors::BRIGHT_GREEN, colors::RESET
                ).as_bytes()).await?;
                stdout.write_all(format!("{}───────────────────────────────\n\n", colors::DIM).as_bytes()).await?;
                stdout.flush().await?;

                // 如果需要确认
                if confirm {
                    stdout.write_all(format!("{}⚠️  Execute this command? (y/N): {}", colors::BRIGHT_YELLOW, colors::RESET).as_bytes()).await?;
                    stdout.flush().await?;

                    let mut confirm_lines = BufReader::new(tokio::io::stdin()).lines();
                    match confirm_lines.next_line().await {
                        Ok(Some(answer)) if answer.to_lowercase() == "y" => {}
                        _ => {
                            stdout.write_all(format!("{}Cancelled{}\n", colors::DIM, colors::RESET).as_bytes()).await?;
                            return Ok(());
                        }
                    }
                }

                // 执行命令
                stdout.write_all(format!("{}▶️ Executing command{}\n", colors::BRIGHT_CYAN, colors::RESET).as_bytes()).await?;
                stdout.write_all(format!("{}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━{}\n", colors::DIM, colors::RESET).as_bytes()).await?;
                stdout.flush().await?;

                // 检查是否是 cd 命令
                let trimmed_cmd = result.command.trim();
                if trimmed_cmd.starts_with("cd ") || trimmed_cmd == "cd" {
                    let path = if trimmed_cmd == "cd" {
                        dirs::home_dir().map(|p| p.to_string_lossy().to_string())
                    } else {
                        Some(trimmed_cmd.trim_start_matches("cd ").to_string())
                    };
                    
                    if let Some(path) = path {
                        let target = std::path::Path::new(&path);
                        let final_path = if path.starts_with('/') {
                            target.to_path_buf()
                        } else {
                            std::env::current_dir().unwrap_or_default().join(target)
                        };
                        
                        match std::env::set_current_dir(&final_path) {
                            Ok(_) => {
                                let new_dir = std::env::current_dir()
                                    .map(|p| p.to_string_lossy().to_string())
                                    .unwrap_or_else(|_| "?".to_string());
                                stdout.write_all(format!("{}Changed directory to {}{}\n", colors::BRIGHT_GREEN, new_dir, colors::RESET).as_bytes()).await?;
                            }
                            Err(e) => {
                                stdout.write_all(format!("{}❌ Failed to change directory: {}{}\n", colors::BRIGHT_RED, colors::RESET, e).as_bytes()).await?;
                            }
                        }
                    }
                } else {
                    match self.engine.execute(&result.command).await {
                        Ok(output) => {
                            // 标准输出用白色
                            stdout.write_all(output.stdout.as_bytes()).await?;
                            if !output.stderr.is_empty() {
                                // 标准错误用红色
                                stdout.write_all(format!("{}{}{}", colors::BRIGHT_RED, output.stderr, colors::RESET).as_bytes()).await?;
                            }
                            stdout.write_all(format!("\n{}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━{}\n", colors::DIM, colors::RESET).as_bytes()).await?;
                        }
                        Err(e) => {
                            stdout.write_all(format!("{}❌ Execution failed: {}{}\n", colors::BRIGHT_RED, colors::RESET, e).as_bytes()).await?;
                        }
                    }
                }
            }
            Err(e) => {
                stdout.write_all(format!("{}❌ Translation failed: {}{}\n", colors::BRIGHT_RED, colors::RESET, e).as_bytes()).await?;
            }
        }

        Ok(())
    }

    /// 处理单次查询
    pub async fn run_query(&self, query: &str) -> Result<()> {
        let result = self.engine.process_and_execute(query).await?;

        println!();
        println!("{}Query:{} {}", colors::BOLD, colors::RESET, result.query);
        println!("{}Command:{} {}{}{}", colors::BOLD, colors::RESET, colors::BRIGHT_GREEN, result.command, colors::RESET);
        println!("{}Risk:{} {}", colors::BOLD, colors::RESET, result.risk_level);

        // 检查是否是 cd 命令
        if result.command.starts_with("cd ") || result.command == "cd" {
            println!();
            println!("{}⚠️  注意: 单次查询模式无法永久改变 shell 目录{}",
                colors::BRIGHT_YELLOW, colors::RESET);
            println!("{}   cd 命令只在 nl2shell 进程内有效{}",
                colors::DIM, colors::RESET);
            println!("{}   如需真正切换目录, 请使用交互式模式: ./nl2shell interactive{}",
                colors::DIM, colors::RESET);
            
            //仍然执行 cd 以便在当前进程内切换
            let path = if result.command == "cd" {
                dirs::home_dir().map(|p| p.to_string_lossy().to_string())
            } else {
                Some(result.command.trim_start_matches("cd ").to_string())
            };
            
            if let Some(path) = path {
                let target = std::path::Path::new(&path);
                let final_path = if path.starts_with('/') {
                    target.to_path_buf()
                } else {
                    std::env::current_dir().unwrap_or_default().join(target)
                };
                
                match std::env::set_current_dir(&final_path) {
                    Ok(_) => {
                        let new_dir = std::env::current_dir()
                            .map(|p| p.to_string_lossy().to_string())
                            .unwrap_or_else(|_| "?".to_string());
                        println!();
                        println!("{}Changed directory to {}{} (仅对当前 nl2shell 进程有效)",
                            colors::BRIGHT_GREEN, new_dir, colors::RESET);
                    }
                    Err(e) => {
                        println!();
                       println!("{}❌ Failed to change directory: {}{}", colors::BRIGHT_RED, colors::RESET, e);
                    }
                }
            }
            return Ok(());
        }

        if let Some(output) = result.output {
            println!();
            println!("{}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━{}", colors::DIM, colors::RESET);
            print!("{}", output.format(true));
            println!("{}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━{}", colors::DIM, colors::RESET);
        }

        Ok(())
    }

    /// 显示配置
    pub fn show_config(&self) {
        println!("{}Current config:{}", colors::BOLD, colors::RESET);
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