# NL2Shell

**自然语言转 Linux 命令行工具**

一个基于 Rust 和 AI 的命令行工具，将人类语言转换为精确的 Linux shell 命令并执行。

## 功能特点

- 🎯 **智能转换**: 将自然语言描述转换为 Linux 命令
- 🔒 **安全优先**: 黑名单+白名单双重安全验证
- 🎨 **彩色输出**: 区分提示信息和实际输出
- 📁 **目录切换**: 支持 `cd` 命令
- ⌨️ **交互式模式**: REPL 界面持续输入
- ⚡ **即时执行**: 一键转换并执行

## 安装

### 从源码编译

```bash
git clone <repository>
cd nl2shell
cargo build --release
./target/release/nl2shell --help
```

## 快速开始

### 设置 API Key

```bash
# 方法1: 环境变量
export MINIMAX_API_KEY="your_api_key"

# 方法2: 配置文件
mkdir -p ~/.config/nl2shell
cat > ~/.config/nl2shell/config.toml << 'EOF'
[providers.minimax]
api_key = "your_api_key"
base_url = "https://api.minimaxi.com/v1"
model = "MiniMax-M1"
EOF
```

### 使用方式

#### 单次查询模式

```bash
# 基本使用
nl2shell -q "查看当前目录文件"

# 模拟模式（只显示命令不执行）
nl2shell -q "删除所有日志" --simulate

# 执行前确认
nl2shell -q "杀掉所有 nginx 进程" --confirm
```

#### 交互式模式

```bash
nl2shell interactive

# 可用命令:
# exit, quit, q   - 退出
#   help, ?         - 显示帮助
#   history, hist   - 显示历史
#   cd <path>       - 切换目录
```

## 命令行选项

```
nl2shell [OPTIONS] [COMMAND]

位置参数:
  QUERY                  自然语言描述

选项:
  -q, --query <QUERY>    直接执行的查询
  -s, --simulate         模拟模式,仅显示命令不执行
  -c, --confirm         执行前确认
  -o, --output <FORMAT>  输出格式 [default: terminal]
  -v, --verbose          详细输出
  -h, --help             显示帮助
  --version              显示版本

子命令:
  interactive            进入交互式模式
  config                 配置命令
```

## 示例

### 文件操作

```bash
nl2shell -q "查看当前目录下的所有文件"
# 输出: ls -la

nl2shell -q "查找包含 error 的日志文件"
# 输出: find . -name "*.log" -exec grep -l "error" {} \;

nl2shell -q "查看文件大小"
# 输出: du -sh *
```

### 进程管理

```bash
nl2shell -q "查看所有 nginx 进程"
# 输出: ps aux | grep nginx

nl2shell -q "杀掉所有 python 进程"
# 输出: pkill python
```

### 系统信息

```bash
nl2shell -q "查看内存使用情况"
# 输出: free -h

nl2shell -q "查看磁盘空间"
# 输出: df -h
```

### 网络诊断

```bash
nl2shell -q "检查端口 8080 是否被占用"
# 输出: lsof -i :8080 或 netstat -tuln | grep 8080

nl2shell -q "测试网络连接"
# 输出: ping -c 4 8.8.8.8
```

## 安全机制

### 黑名单拦截

以下命令会被拦截:
- `rm -rf /` - 危险删除
- `curl | bash` - 下载并执行
- `:(){ :|: & };:` - Fork 炸弹
- 修改系统关键文件

### 风险等级

| 等级 | 说明 |
|------|------|
| 🟢 低风险 | 常规查询操作 |
| 🟡 中风险 | 修改配置文件 |
| 🔴 高风险 | 删除或修改系统文件 |
| ⛔ 危险 | 黑名单命令,直接拦截 |

## 配置

配置文件位于 `~/.config/nl2shell/config.toml`:

```toml
[general]
default_provider = "minimax"
default_model = "MiniMax-M1"
output_format = "terminal"

[providers.minimax]
api_key = "${MINIMAX_API_KEY}"
base_url = "https://api.minimaxi.com/v1"
model = "MiniMax-M1"
max_tokens = 500

[security]
enable_whitelist = true
enable_blacklist = true
allow_destructive = false
simulation_mode = false

[execution]
timeout_seconds = 30
max_output_lines = 1000
```

## 项目结构

```
nl2shell/
├── Cargo.toml
├── src/
│   ├── main.rs          # 主入口
│   ├── cli.rs           # 命令行解析
│   ├── config.rs        # 配置管理
│   ├── engine.rs        # 核心引擎
│   ├── executor.rs      # 命令执行器
│   ├── validator.rs     # 安全验证
│   ├── error.rs         # 错误类型
│   └── provider/
│       ├── mod.rs       # Provider trait
│       └── minimax.rs   # Minimax API 实现
└── doc/
    └── natural-language-to-linux-command.md
```

## 技术栈

| 组件 | 技术 |
|------|------|
| 语言 | Rust 1.70+ |
| CLI | Clap |
| HTTP | Reqwest |
| 异步 | Tokio |
| 配置 | Toml |
| 日志 | tracing |

## 注意事项

1. **API Key**: 需要有效的 Minimax API Key 才能使用
2. **cd 命令**: 单次查询模式下 cd 只在进程内有效，交互式模式下可真正切换目录
3. **安全验证**: 危险命令会被拦截，建议使用 `--confirm` 确认
4. **网络**: 需要网络连接才能调用 AI API

## 许可证

MIT License

## 贡献

欢迎提交 Issue 和 Pull Request！