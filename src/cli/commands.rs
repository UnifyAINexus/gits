use anyhow::Result;
use colored::*;
use git2::Time;
use std::process::Command;

use crate::cli::{Commands, ConfigAction, RemoteAction};
use crate::config;
use crate::git;
use crate::utils::display;

/// 透传给系统 git 命令
fn git_passthrough(subcmd: &str, args: &[String]) -> Result<()> {
    let status = Command::new("git")
        .arg(subcmd)
        .args(args)
        .status()?;
    if !status.success() {
        std::process::exit(status.code().unwrap_or(1));
    }
    Ok(())
}

/// 执行子命令
pub fn execute(command: Commands) -> Result<()> {
    match command {
        Commands::Add { paths } => git_passthrough("add", &paths),
        Commands::Pull { remote, branch } => {
            let mut args = Vec::new();
            if let Some(r) = remote { args.push(r); }
            if let Some(b) = branch { args.push(b); }
            git_passthrough("pull", &args)
        }
        Commands::Diff { args } => git_passthrough("diff", &args),
        Commands::Push { remote, branch } => cmd_push(remote, branch),
        Commands::Status => cmd_status(),
        Commands::Remote { action } => cmd_remote(action),
        Commands::Config { action } => cmd_config(action),
        Commands::Log { limit } => cmd_log(limit),
        Commands::Commit { message, all } => cmd_commit(&message, all),
        Commands::Stash { args } => git_passthrough("stash", &args),
        Commands::Branch { args } => git_passthrough("branch", &args),
        Commands::Checkout { args } => git_passthrough("checkout", &args),
        Commands::Fetch { args } => git_passthrough("fetch", &args),
        Commands::Merge { args } => git_passthrough("merge", &args),
        Commands::Rebase { args } => git_passthrough("rebase", &args),
    }
}

/// push 命令：推送到远程仓库
fn cmd_push(target_remotes: Vec<String>, branch: Option<String>) -> Result<()> {
    display::print_banner();

    let cfg = config::load()?;
    let repo = git::open_repo()?;

    // 确定要推送的分支
    let branch = match branch {
        Some(b) => b,
        None => git::current_branch(&repo)?,
    };

    println!("  {} {}", "分支:".dimmed(), branch.green().bold());

    // 确定要推送的远程仓库
    let remotes: Vec<&config::RemoteConfig> = if target_remotes.is_empty() {
        cfg.enabled_remotes()
    } else {
        target_remotes
            .iter()
            .filter_map(|name| cfg.find_remote(name))
            .collect()
    };

    if remotes.is_empty() {
        println!("\n  {} 没有配置任何远程仓库，请先运行 {}", "!".yellow(), "gits config init".cyan());
        return Ok(());
    }

    // 同步远程仓库配置到本地 Git
    git::sync_remotes(&repo, &remotes)?;

    println!("\n  {} 推送到 {} 个远程仓库...\n", "🚀".to_string(), remotes.len());

    // 推送到每个远程仓库
    let mut results = Vec::new();
    for remote_cfg in &remotes {
        println!("  {} {}...", "→".blue(), remote_cfg.name);
        let result = git::push_to_remote(&repo, &remote_cfg.name, &branch)?;
        result.display();
        results.push(result);
    }

    display::print_push_summary(&results);
    Ok(())
}

/// status 命令：显示状态
fn cmd_status() -> Result<()> {
    display::print_banner();

    let cfg = config::load()?;
    let repo = git::open_repo()?;
    let branch = git::current_branch(&repo)?;
    let summary = git::status_summary(&repo)?;
    let remotes = cfg.enabled_remotes();

    display::print_status(&branch, &summary, &remotes);
    Ok(())
}

/// remote 命令：管理远程仓库
fn cmd_remote(action: RemoteAction) -> Result<()> {
    let repo = git::open_repo()?;

    match action {
        RemoteAction::Add { name, url } => {
            git::add_remote(&repo, &name, &url)?;
            println!("  {} 已添加远程仓库: {} → {}", "✓".green(), name.cyan(), url);
        }
        RemoteAction::Remove { name } => {
            git::remove_remote(&repo, &name)?;
            println!("  {} 已删除远程仓库: {}", "✓".green(), name.cyan());
        }
        RemoteAction::List => {
            let remotes = git::list_remotes(&repo);
            if remotes.is_empty() {
                println!("  {} 没有配置任何远程仓库", "!".yellow());
            } else {
                println!("  {}:", "远程仓库".dimmed());
                for name in &remotes {
                    let remote = repo.find_remote(name)?;
                    let url = remote.url().unwrap_or("(无 URL)");
                    println!("    {} → {}", name.cyan(), url);
                }
            }
        }
    }
    Ok(())
}

/// config 命令：管理配置文件
fn cmd_config(action: ConfigAction) -> Result<()> {
    match action {
        ConfigAction::Init => {
            let path = config::init_project_config()?;
            println!("  {} 配置文件已创建: {}", "✓".green(), path.display().to_string().cyan());
            println!("  {} 请编辑配置文件，填入你的远程仓库地址", "→".blue());
        }
        ConfigAction::Show => {
            let cfg = config::load()?;
            println!("  {}:", "当前配置".dimmed());
            println!();
            println!("  {}: branch={}, parallel={}, auto_fetch={}",
                "设置".dimmed(),
                cfg.settings.default_branch.green(),
                cfg.settings.parallel_push,
                cfg.settings.auto_fetch
            );
            println!();
            if cfg.remotes.is_empty() {
                println!("  {} 没有配置远程仓库", "!".yellow());
            } else {
                let remotes: Vec<&config::RemoteConfig> = cfg.remotes.iter().collect();
                let summary = crate::git::StatusSummary::default();
                let branch = String::new();
                display::print_status(&branch, &summary, &remotes);
            }
        }
        ConfigAction::AddRemote { name, url } => {
            let mut cfg = config::load()?;
            if cfg.find_remote(&name).is_some() {
                anyhow::bail!("远程仓库 '{}' 已存在于配置中", name);
            }
            cfg.remotes.push(config::RemoteConfig {
                name: name.clone(),
                url: url.clone(),
                enabled: true,
            });
            let path = config::Config::project_config_path()
                .unwrap_or_else(|| {
                    dirs::home_dir()
                        .unwrap_or_default()
                        .join(".gits")
                        .join("config.toml")
                });
            config::save(&cfg, &path)?;
            println!("  {} 已添加到配置: {} → {}", "✓".green(), name.cyan(), url);
        }
        ConfigAction::RemoveRemote { name } => {
            let mut cfg = config::load()?;
            let before_len = cfg.remotes.len();
            cfg.remotes.retain(|r| r.name != name);
            if cfg.remotes.len() == before_len {
                anyhow::bail!("配置中不存在远程仓库 '{}'", name);
            }
            let path = config::Config::project_config_path()
                .unwrap_or_else(|| {
                    dirs::home_dir()
                        .unwrap_or_default()
                        .join(".gits")
                        .join("config.toml")
                });
            config::save(&cfg, &path)?;
            println!("  {} 已从配置中删除: {}", "✓".green(), name.cyan());
        }
    }
    Ok(())
}

/// log 命令：查看提交历史
fn cmd_log(limit: usize) -> Result<()> {
    let repo = git::open_repo()?;
    let mut revwalk = repo.revwalk()?;
    match revwalk.push_head() {
        Ok(_) => {}
        Err(_) => {
            println!("  {} 仓库没有任何提交", "!".yellow());
            return Ok(());
        }
    }
    revwalk.set_sorting(git2::Sort::TIME)?;

    println!("  {}:", "提交历史".dimmed());
    println!();

    for (i, oid) in revwalk.enumerate() {
        if i >= limit {
            break;
        }
        let oid = oid?;
        let commit = repo.find_commit(oid)?;
        let short_id = &oid.to_string()[..7];
        let author = commit.author();
        let author_name = author.name().unwrap_or("未知");
        let time = author.when();
        let time_str = format_time(&time);
        let message = commit.summary().unwrap_or("");

        display::print_log_entry(short_id, author_name, &time_str, message);
    }
    Ok(())
}

/// commit 命令：添加文件并提交
fn cmd_commit(message: &str, all: bool) -> Result<()> {
    let repo = git::open_repo()?;

    if all {
        // 添加所有变更文件
        let mut index = repo.index()?;
        index.add_all(["*"].iter(), git2::IndexAddOption::DEFAULT, None)?;
        index.write()?;
        println!("  {} 已暂存所有变更文件", "✓".green());
    }

    let mut index = repo.index()?;
    let tree_id = index.write_tree()?;
    let tree = repo.find_tree(tree_id)?;

    let signature = repo.signature()?;

    // 判断是否为首次提交（无父提交）
    let parents: Vec<git2::Commit> = match repo.head() {
        Ok(head) => {
            if let Some(oid) = head.target() {
                vec![repo.find_commit(oid)?]
            } else {
                vec![]
            }
        }
        Err(_) => vec![],
    };

    let parent_refs: Vec<&git2::Commit> = parents.iter().collect();

    if parent_refs.is_empty() {
        repo.commit(
            Some("HEAD"),
            &signature,
            &signature,
            message,
            &tree,
            &[],
        )?;
    } else {
        repo.commit(
            Some("HEAD"),
            &signature,
            &signature,
            message,
            &tree,
            &parent_refs,
        )?;
    }

    println!("  {} 已提交: {}", "✓".green(), message);
    Ok(())
}

/// 格式化 Git 时间
fn format_time(time: &Time) -> String {
    let seconds = time.seconds();
    let datetime = chrono_naive_from_timestamp(seconds);
    datetime
}

fn chrono_naive_from_timestamp(timestamp: i64) -> String {
    // 简单的时间格式化，不依赖 chrono
    let days = timestamp / 86400;
    let remaining = timestamp % 86400;
    let hours = remaining / 3600;
    let minutes = (remaining % 3600) / 60;

    // 从 1970-01-01 开始计算日期（简化版）
    let year = 1970 + days / 365;
    let day_of_year = days % 365;
    let month = (day_of_year / 30) + 1;
    let day = (day_of_year % 30) + 1;

    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        year,
        month.min(12),
        day.min(31),
        hours,
        minutes
    )
}
