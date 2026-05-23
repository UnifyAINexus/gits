pub mod commands;

use clap::{Parser, Subcommand};

/// Git 多平台推送工具 - 同时推送到 GitHub 和 cnb.cool
#[derive(Parser, Debug)]
#[command(name = "gits", version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// 添加文件到暂存区（透传 git add）
    Add {
        /// 文件路径（支持多个）
        #[arg(trailing_var_arg = true, required = true)]
        paths: Vec<String>,
    },
    /// 从远程仓库拉取（透传 git pull）
    Pull {
        /// 远程仓库名称
        #[arg(short, long)]
        remote: Option<String>,
        /// 分支名称
        #[arg(short, long)]
        branch: Option<String>,
    },
    /// 查看 diff（透传 git diff）
    Diff {
        /// 附加参数
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },
    /// 推送到所有（或指定）远程仓库
    Push {
        /// 只推送到指定的远程仓库（可多次使用）
        #[arg(short, long)]
        remote: Vec<String>,
        /// 推送的分支（默认读取当前分支）
        #[arg(short, long)]
        branch: Option<String>,
    },
    /// 查看 Git 状态和远程仓库配置
    Status,
    /// 管理远程仓库
    Remote {
        #[command(subcommand)]
        action: RemoteAction,
    },
    /// 管理配置文件
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// 查看提交历史
    Log {
        /// 显示条目数量
        #[arg(short, long, default_value = "10")]
        limit: usize,
    },
    /// 添加文件并提交
    Commit {
        /// 提交消息
        #[arg(short, long)]
        message: String,
        /// 是否添加所有文件
        #[arg(short = 'a', long)]
        all: bool,
    },
    /// 暂存工作区（透传 git stash）
    Stash {
        /// stash 子命令和参数
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },
    /// 分支管理（透传 git branch）
    Branch {
        /// 分支名和参数
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },
    /// 切换分支（透传 git checkout）
    Checkout {
        /// 分支名和参数
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },
    /// 获取远程更新（透传 git fetch）
    Fetch {
        /// 远程仓库和参数
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },
    /// 合并分支（透传 git merge）
    Merge {
        /// 分支名和参数
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },
    /// 变基（透传 git rebase）
    Rebase {
        /// 分支名和参数
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },
}

#[derive(Subcommand, Debug)]
pub enum RemoteAction {
    /// 添加远程仓库
    Add {
        /// 远程仓库名称
        name: String,
        /// 远程仓库 URL
        url: String,
    },
    /// 删除远程仓库
    Remove {
        /// 远程仓库名称
        name: String,
    },
    /// 列出所有远程仓库
    List,
}

#[derive(Subcommand, Debug)]
pub enum ConfigAction {
    /// 初始化配置文件
    Init,
    /// 显示当前配置
    Show,
    /// 添加远程仓库到配置
    AddRemote {
        /// 远程仓库名称
        name: String,
        /// 远程仓库 URL
        url: String,
    },
    /// 从配置中删除远程仓库
    RemoveRemote {
        /// 远程仓库名称
        name: String,
    },
}
