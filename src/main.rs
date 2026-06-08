//! NL2Shell - 自然语言转 Linux 命令行工具
//!
//! 一个基于 Rust 和 AI 的命令行工具,将人类语言转换为 Linux 命令

mod cli;
mod config;
mod engine;
mod error;
mod executor;
mod provider;
mod validator;

use crate::cli::{Cli, CliRunner};
use crate::config::Config;
use crate::engine::Engine;
use clap::Parser;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 初始化日志
    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(EnvFilter::from_default_env())
        .init();

    // 解析命令行参数
    let cli = Cli::parse();

    // 设置日志级别
    if cli.verbose {
        std::env::set_var("RUST_LOG", "debug");
    }

    // 加载配置
    let config = Config::load().map_err(|e| {
        eprintln!("配置加载失败: {}", e);
        e
    })?;

    // 创建引擎
    let engine = Engine::new(config.clone());

    // 创建 CLI 运行器
    let runner = CliRunner::new(engine, config.clone());

    // 处理命令
    match cli.command {
        Some(cli::Commands::Interactive { confirm }) => {
            runner.run_repl(confirm).await?;
        }
        Some(cli::Commands::Config { show, reset }) => {
            if show {
                runner.show_config();
            }
            if reset {
                let default_config = Config::default();
                default_config.save()?;
                println!("配置已重置为默认值");
            }
        }
        None => {
            if let Some(query) = cli.query {
                runner.run_query(&query).await?;
            } else {
                // 没有提供查询,进入交互式模式
                runner.run_repl(cli.confirm).await?;
            }
        }
    }

    Ok(())
}
