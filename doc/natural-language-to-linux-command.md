# Natural Language to Linux Command (NL2Shell)

## 1. 项目概述

### 1.1 项目名称
**NL2Shell** - 自然语言转 Linux 命令行工具

### 1.2 项目简介
一个基于 Rust 编写的命令行工具,旨在通过人工智能将用户的自然语言描述转换为精确的 Linux shell 命令并执行,最终返回命令执行结果。

### 1.3 核心价值
- 降低 Linux 命令行使用门槛
- 提升效率,用户无需记忆复杂命令语法
- 提供即时反馈和结果展示

---

## 2. 功能需求分析

### 2.1 核心功能

#### F1: 自然语言输入解析
- **描述**: 接收用户输入的自然语言文本
- **输入示例**:
  - "查看当前目录下的所有文件"
  - "查找包含 'error' 的日志文件"
  - "杀掉所有 nginx 进程"
  - "查看端口 8080 是否被占用"

#### F2: AI 驱动命令转换
- **描述**: 将自然语言转换为 Linux 命令
- **技术要求**:
  - 集成 **Minimax API** (MiniMax-M1 模型)
  - 支持流式响应显示转换过程
  - 命令缓存机制避免重复调用
  - 支持上下文记忆优化命令生成

#### F3: 命令执行与结果返回
- **描述**: 执行转换后的命令并返回结果
- **功能点**:
  - 支持模拟执行模式(只显示命令不执行)
  - 标准输出/标准错误分离处理
  - 执行超时控制
  - 退出码捕获

#### F4: 安全机制
- **描述**: 防止恶意或危险命令执行
- **功能点**:
  - 白名单机制(允许的命令类型)
  - 黑名单机制(禁止的命令如 `rm -rf /`)
  - 命令预览与确认
  - 沙箱执行选项

### 2.2 用户交互功能

#### F5: 交互式模式
- **描述**: 提供交互式 REPL 界面
- **功能点**:
  - 持续输入自然语言
  - 命令历史记录
  - 自动补全

#### F6: 单次执行模式
- **描述**: 一次性命令转换与执行
- **使用方式**:
  ```bash
  nl2shell --query "查看内存使用情况"
  ```

#### F7: 配置管理
- **描述**: 管理 API 配置和用户偏好
- **功能点**:
  - API Key 配置
  - 默认模型选择
  - 输出格式配置(JSON/Terminal)

### 2.3 输出功能

#### F8: 结果展示
- **描述**: 格式化展示命令执行结果
- **功能点**:
  - 原始输出显示
  - 高亮语法输出
  - JSON 格式化输出
  - 分页显示长输出

---

## 3. 非功能需求

### 3.1 性能需求
- 命令转换响应时间 < 3秒 (网络正常情况下)
- 启动时间 < 1秒
- 内存占用 < 100MB

### 3.2 兼容性需求
- 支持 Linux 主流发行版 (Ubuntu, Debian, Fedora, CentOS)
- 支持 bash, zsh, fish shell
- 兼容 x86_64 和 ARM64 架构

### 3.3 可扩展性需求
- 模块化设计便于添加新的 AI provider
- 插件系统支持自定义命令模板
- API 兼容旧版本

---

## 4. 系统架构

### 4.1 整体架构图

```mermaid
graph TB
    subgraph CLI层
        A[命令行入口] --> B[命令解析器]
        B --> C[交互式模式]
        B --> D[单次执行模式]
    end
    
    subgraph 核心层
        E[自然语言处理器] --> F[命令转换引擎]
        F --> G[命令验证器]
        G --> H[命令执行器]
    end
    
    subgraph AI层
        I[AI Provider 接口] --> J[Minimax Adapter]
    end
    
    subgraph 安全层
        M[白名单检查] --> N[黑名单检查]
        N --> O[风险评估]
        O --> P[执行决策]
    end
    
    C --> E
    D --> E
    H --> Q[结果格式化器]
    Q --> R[终端输出]
```

### 4.2 核心模块设计

| 模块 | 职责 | 关键接口 |
|------|------|----------|
| `cli` | 命令行解析与交互 | `Command::parse()`, `run_repl()` |
| `engine` | AI 调用与命令生成 | `process()`, `process_and_execute()` |
| `executor` | 命令执行管理 | `execute()`, `simulate()` |
| `validator` | 安全验证 | `validate()`, `risk_assess()` |
| `config` | 配置管理 | `load()`, `save()` |
| `provider` | AI Provider 抽象与实现 | `AIProvider` trait, `MinimaxProvider` |

### 4.3 数据流

```mermaid
sequenceDiagram
    participant User
    participant CLI
    participant Engine
    participant MinimaxAPI
    participant Validator
    participant Executor
    participant Formatter

    User->>CLI: 输入自然语言
    CLI->>Engine: 传递输入
    Engine->>MinimaxAPI: 调用 AI API
    MinimaxAPI-->>Engine: 返回命令
    Engine->>Validator: 安全检查
    Validator-->>Engine: 验证通过
    Engine->>Executor: 执行命令
    Executor-->>Formatter: 返回结果
    Formatter-->>User: 格式化输出
```

---

## 5. 技术方案

### 5.1 技术栈

| 层级 | 技术选型 | 说明 |
|------|----------|------|
| 语言 | Rust 1.70+ | 性能和安全性 |
| CLI 框架 | Clap | 命令行解析 |
| HTTP 客户端 | Reqwest | AI API 调用 |
| 异步运行时 | Tokio | 异步支持 |
| 配置存储 | Toml | 配置文件 |
| 日志 | tracing | 结构化日志 |

### 5.2 AI Provider 集成

```mermaid
classDiagram
    class AIProvider {
        <<trait>>
        +translate(prompt: &str) -> Result<String>
        +set_api_key(key: &str)
    }
    
    class MinimaxProvider {
        -api_key: String
        -model: String
        -base_url: String
        +translate(prompt: &str) -> Result<String>
    }
    
    AIProvider <|-- MinimaxProvider
```

### 5.3 安全策略

#### 黑名单命令模式
```
rm\s+-rf\s+.*
:\s*!.*bash
sudo\s+su
>*\s+/etc/passwd
```

#### 白名单命令类别
- 文件操作: ls, cat, find, grep, chmod, chown
- 进程管理: ps, kill, pkill, top
- 网络诊断: netstat, ss, ping, curl, wget
- 系统信息: df, du, free, uname, whoami
- 包管理: apt, yum, dnf, pacman

---

## 6. 用户界面设计

### 6.1 命令行接口

```bash
nl2shell [OPTIONS] <QUERY>

位置参数:
  QUERY                  自然语言描述

选项:
  -s, --simulate         模拟模式,仅显示命令不执行
  -c, --confirm         执行前确认
  -o, --output <FORMAT> 输出格式 [default: terminal] [possible: terminal, json]
  -v, --verbose          详细输出
  -h, --help             显示帮助
  --version              显示版本
```

### 6.2 交互式模式界面

```
+------------------------------------------------------+
|  NL2Shell Interactive Mode                          |
|  Input 'exit' to quit, 'help' for help             |
+------------------------------------------------------+

nl2shell> 查看当前目录文件
[Converting...] "查看当前目录文件" -> [ls -la]

[Executing command]
---

total 48
drwxr-xr-x  4 kavin kavin 4096 Jun  8 01:30 .
drwxr-xr-x 12 kavin kavin 4096 Jun  8 01:30 ..
drwxr-xr-x  2 kavin kavin 4096 Jun  8 01:30 Desktop
-rw-r--r--  1 kavin kavin 4096 Jun  8 01:30 readme.md

nl2shell> _
```

---

## 7. 配置方案

### 7.1 配置文件结构 (`~/.config/nl2shell/config.toml`)

```toml
[general]
default_provider = "minimax"
default_model = "MiniMax-M1"
output_format = "terminal"
auto_confirm = false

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

### 7.2 环境变量

| 变量名 | 说明 |
|--------|------|
| `MINIMAX_API_KEY` | Minimax API Key (必需) |

---

## 8. 错误处理

### 8.1 错误类型

| 错误码 | 类型 | 说明 | 用户提示 |
|--------|------|------|----------|
| E001 | API_ERROR | AI API 调用失败 | "无法连接到 AI 服务,请检查网络或 API 配置" |
| E002 | INVALID_RESPONSE | AI 返回格式错误 | "AI 返回格式异常,无法解析命令" |
| E003 | COMMAND_BLOCKED | 命令被安全机制拦截 | "该命令存在安全风险,已拒绝执行" |
| E004 | EXECUTION_FAILED | 命令执行失败 | "命令执行失败: {具体错误}" |
| E005 | TIMEOUT | 执行超时 | "命令执行超时,请检查目标服务状态" |

---

## 9. 项目结构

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
    └── natural-language-to-linux-command.md  # 需求文档
```

---

## 10.快速开始

### 10.1 安装

```bash
#克隆项目
git clone <repository>
cd nl2shell

# 编译
cargo build --release

# 运行
./target/release/nl2shell --help
```

### 10.2 使用

```bash
# 设置 API Key
export MINIMAX_API_KEY="your_api_key"

# 单次执行
nl2shell --query "查看当前目录文件"

# 交互式模式
nl2shell interactive

# 模拟模式（只显示命令不执行）
nl2shell --simulate --query "删除所有日志"
```

---

## 11. 未来扩展方向

1. **多语言支持**: 支持中文、英文、日文等多种自然语言输入
2. **批量处理**: 支持从文件批量读取自然语言描述
3. **管道支持**: 与其他命令行工具配合使用
4. **历史学习**: 根据用户习惯优化命令生成
5. **自定义模板**: 用户可定义命令模板和别名
6. **跨平台**: 支持 macOS 和 Windows 子系统(WSL)

---

## 12. 附录

### 12.1 参考资料
- Rust Book: https://doc.rust-lang.org/book/
- Clap 文档: https://docs.rs/clap/
- Minimax API: https://www.minimaxi.com/document

### 12.2 术语表

| 术语 | 定义 |
|------|------|
| NL2Shell | Natural Language to Shell,项目名称 |
| LLM | Large Language Model,大语言模型 |
| Provider | AI 服务提供商 |
| REPL | Read-Eval-Print Loop,交互式解释器 |
| Whitelist | 白名单,允许执行的命令列表 |
| Blacklist | 黑名单,禁止执行的命令列表 |

---

*文档版本: 1.1*  
*最后更新: 2026-06-08*  
*作者: NL2Shell Team*