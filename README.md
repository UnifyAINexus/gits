# gits ⚡

一个 Rust 命令行工具，用于管理 Git 多平台远程仓库推送，支持同时推送到 GitHub 和 cnb.cool。

## 功能特性

- 🚀 **多平台推送** - 一次命令同时推送到 GitHub 和 cnb.cool
- 📋 **状态查看** - 快速查看 Git 工作区状态和远程仓库配置
- 🔧 **远程仓库管理** - 添加、删除、列出远程仓库
- ⚙️ **配置管理** - TOML 格式配置文件，支持全局和项目级配置
- 📝 **提交历史** - 查看简洁的提交日志
- 💾 **完整 Git 操作** - add、pull、diff、commit、stash、branch、checkout、fetch、merge、rebase 全部支持
- 🎨 **美化输出** - 彩色终端输出，表格展示

## 安装

### 从源码编译

```bash
git clone https://github.com/UnifyAINexus/gits.git
cd gits
cargo build --release
```

将 `target/release/gits.exe` 复制到 PATH 目录：

```bash
# 方式一：复制到 .cargo\bin
copy target\release\gits.exe %USERPROFILE%\.cargo\bin\gits.exe

# 方式二：使用 cargo install
cargo install --path .
```

## 命令参考

### 核心功能（gits 独有）

#### `gits push` - 多平台推送

```bash
gits push                          # 推送到所有启用的远程仓库
gits push --remote github          # 只推送到 GitHub
gits push --remote cnb             # 只推送到 cnb.cool
gits push --branch develop         # 推送指定分支
```

#### `gits status` - 查看状态

```bash
gits status
```

输出示例：
```
⚡ gits v0.1.0

  分支: main

  工作区状态:
    ✓ 工作区干净

  远程仓库配置:
┌────────┬──────────────────────────────────────────┬────────┐
│ 名称   │ URL                                      │ 状态   │
├────────┼──────────────────────────────────────────┼────────┤
│ github │ https://github.com/user/repo.git        │ ✓ 启用 │
│ cnb    │ https://cnb.cool/user/repo.git          │ ✓ 启用 │
└────────┴──────────────────────────────────────────┴────────┘
```

#### `gits config` - 配置管理

```bash
gits config init                       # 初始化配置文件
gits config show                       # 显示当前配置
gits config add-remote github <url>    # 添加远程仓库到配置
gits config remove-remote github       # 从配置中删除远程仓库
```

#### `gits remote` - 远程仓库管理

```bash
gits remote add github https://github.com/user/repo.git
gits remote remove old-remote
gits remote list
```

#### `gits log` - 提交历史

```bash
gits log               # 默认显示最近 10 条
gits log --limit 20    # 显示最近 20 条
```

#### `gits commit` - 提交

```bash
gits commit -m "feat: add new feature"      # 提交已暂存的文件
gits commit -m "fix: bug fix" --all          # 添加所有文件并提交
```

### Git 透传命令

以下命令直接透传给系统 `git`，行为与 `git` 完全一致，自动复用系统凭据管理器：

| 命令 | 说明 | 示例 |
|------|------|------|
| `gits add` | 添加文件到暂存区 | `gits add .` `gits add src/main.rs` |
| `gits pull` | 从远程拉取 | `gits pull` `gits pull --remote origin` |
| `gits diff` | 查看差异 | `gits diff` `gits diff --cached` |
| `gits fetch` | 获取远程更新 | `gits fetch` `gits fetch --all` |
| `gits branch` | 分支管理 | `gits branch` `gits branch -d old` |
| `gits checkout` | 切换分支 | `gits checkout main` `gits checkout -b feature` |
| `gits stash` | 暂存工作区 | `gits stash` `gits stash pop` |
| `gits merge` | 合并分支 | `gits merge feature` |
| `gits rebase` | 变基 | `gits rebase main` |

## 配置文件

配置文件支持两个级别：

| 级别 | 路径 | 说明 |
|------|------|------|
| 项目级 | `.gits.toml` | 优先级更高，推荐放在项目根目录 |
| 全局级 | `~/.gits/config.toml` | 作为默认配置 |

### 配置示例

```toml
[settings]
default_branch = "main"
parallel_push = false
auto_fetch = true

[[remotes]]
name = "github"
url = "https://github.com/yourname/yourrepo.git"
enabled = true

[[remotes]]
name = "cnb"
url = "https://cnb.cool/yourname/yourrepo.git"
enabled = true
```

## 认证方式

支持两种认证方式，根据 URL 自动选择：

- **SSH** (`git@...`)：使用 `~/.ssh/id_rsa` 密钥
- **HTTPS** (`https://...`)：使用系统 Git Credential Manager（自动弹出登录）

## 典型工作流

```bash
# 初始化配置
gits config init

# 编辑 .gits.toml 填入你的仓库地址

# 日常开发
gits add .
gits commit -m "feat: new feature"
gits push                    # 同时推送到 GitHub 和 cnb.cool

# 查看状态
gits status

# 切换分支
gits checkout -b feature-x
gits add .
gits commit -m "feat: x"
gits push

# 合并回主分支
gits checkout main
gits merge feature-x
gits push
```

## 项目结构

```
gits/
├── Cargo.toml              # 项目配置与依赖
├── .gitignore
├── .gits.toml              # 项目级配置（已配置你的仓库）
├── config.example.toml     # 配置文件示例
├── README.md
└── src/
    ├── main.rs             # 程序入口
    ├── cli/
    │   ├── mod.rs          # CLI 参数定义（clap）
    │   └── commands.rs     # 子命令实现
    ├── config/
    │   ├── mod.rs          # 配置加载/保存
    │   └── types.rs        # 配置类型定义
    ├── git/
    │   ├── mod.rs          # 模块导出
    │   ├── operations.rs   # Git 基础操作
    │   └── remote.rs       # 远程仓库管理与推送
    └── utils/
        ├── mod.rs
        └── display.rs      # 终端美化输出
```

## 依赖

| 依赖 | 版本 | 说明 |
|------|------|------|
| clap | 4.x | 命令行参数解析 |
| serde | 1.x | 序列化/反序列化 |
| toml | 0.8 | TOML 配置解析 |
| git2 | 0.18 | Git 操作（libgit2 绑定） |
| colored | 2.x | 终端彩色输出 |
| comfy-table | 7.x | 表格展示 |
| anyhow | 1.x | 错误处理 |
| dirs | 5.x | 系统目录路径 |

## License

MIT
