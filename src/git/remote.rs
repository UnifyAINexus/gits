use anyhow::{Context, Result};
use colored::*;
use git2::Repository;
use std::process::Command;

use crate::config::RemoteConfig;

/// 添加远程仓库到本地 Git 仓库
pub fn add_remote(repo: &Repository, name: &str, url: &str) -> Result<()> {
    repo.remote(name, url)
        .with_context(|| format!("无法添加远程仓库 '{}': {}", name, url))?;
    Ok(())
}

/// 从本地 Git 仓库删除远程仓库
pub fn remove_remote(repo: &Repository, name: &str) -> Result<()> {
    repo.remote_delete(name)
        .with_context(|| format!("无法删除远程仓库 '{}'", name))?;
    Ok(())
}

/// 列出本地 Git 仓库中的远程仓库
pub fn list_remotes(repo: &Repository) -> Vec<String> {
    repo.remotes()
        .map(|remotes| {
            remotes
                .iter()
                .filter_map(|r| r.map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default()
}

/// 同步配置中的远程仓库到本地 Git 仓库
pub fn sync_remotes(repo: &Repository, remotes: &[&RemoteConfig]) -> Result<()> {
    for remote_cfg in remotes {
        match repo.find_remote(&remote_cfg.name) {
            Ok(_) => {
                // 已存在，更新 URL
                repo.remote_set_url(&remote_cfg.name, &remote_cfg.url)
                    .with_context(|| format!("无法更新远程仓库 '{}' 的 URL", remote_cfg.name))?;
            }
            Err(_) => {
                // 不存在，添加
                add_remote(repo, &remote_cfg.name, &remote_cfg.url)?;
            }
        }
    }
    Ok(())
}

/// 推送到指定远程仓库（使用系统 git 命令以复用凭据管理器）
pub fn push_to_remote(
    _repo: &Repository,
    remote_name: &str,
    branch: &str,
) -> Result<PushResult> {
    let output = Command::new("git")
        .args(["push", remote_name, branch])
        .output()
        .with_context(|| format!("无法执行 git push 命令"))?;

    if output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let msg = if stderr.trim().is_empty() {
            "推送成功".to_string()
        } else {
            format!("推送成功: {}", stderr.trim())
        };
        Ok(PushResult {
            remote: remote_name.to_string(),
            success: true,
            message: msg,
        })
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Ok(PushResult {
            remote: remote_name.to_string(),
            success: false,
            message: format!("推送失败: {}", stderr.trim()),
        })
    }
}

#[derive(Debug)]
pub struct PushResult {
    pub remote: String,
    pub success: bool,
    pub message: String,
}

impl PushResult {
    pub fn display(&self) {
        if self.success {
            println!("  {} {} - {}", "✓".green().bold(), self.remote.green(), self.message);
        } else {
            println!("  {} {} - {}", "✗".red().bold(), self.remote.red(), self.message);
        }
    }
}
