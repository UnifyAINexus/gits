use anyhow::{Context, Result};
use git2::{Repository, StatusOptions};
use std::path::Path;

/// 打开当前目录的 Git 仓库
pub fn open_repo() -> Result<Repository> {
    let repo = Repository::open(Path::new("."))
        .context("当前目录不是 Git 仓库")?;
    Ok(repo)
}

/// 获取当前分支名
pub fn current_branch(repo: &Repository) -> Result<String> {
    match repo.head() {
        Ok(head) => {
            let branch = head
                .shorthand()
                .unwrap_or("HEAD")
                .to_string();
            Ok(branch)
        }
        Err(_) => {
            // 新仓库，尚未有任何提交
            Ok("main (尚未提交)".to_string())
        }
    }
}

/// 获取工作区状态摘要
pub fn status_summary(repo: &Repository) -> Result<StatusSummary> {
    let mut opts = StatusOptions::new();
    opts.include_untracked(true);
    let statuses = repo.statuses(Some(&mut opts))
        .context("无法获取仓库状态")?;

    let mut summary = StatusSummary::default();
    for entry in statuses.iter() {
        let flags = entry.status();
        if flags.is_index_new() || flags.is_wt_new() {
            summary.untracked += 1;
        }
        if flags.is_index_modified() || flags.is_wt_modified() {
            summary.modified += 1;
        }
        if flags.is_index_deleted() || flags.is_wt_deleted() {
            summary.deleted += 1;
        }
        if flags.is_conflicted() {
            summary.conflicted += 1;
        }
    }
    Ok(summary)
}

#[derive(Debug, Default)]
pub struct StatusSummary {
    pub untracked: usize,
    pub modified: usize,
    pub deleted: usize,
    pub conflicted: usize,
}

impl StatusSummary {
    pub fn is_clean(&self) -> bool {
        self.untracked == 0
            && self.modified == 0
            && self.deleted == 0
            && self.conflicted == 0
    }
}
