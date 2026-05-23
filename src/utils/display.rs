use colored::*;
use comfy_table::{presets::UTF8_FULL, Cell, Color, Table};

use crate::config::RemoteConfig;
use crate::git::StatusSummary;

/// 打印程序横幅
pub fn print_banner() {
    println!(
        "\n{} {}\n",
        "⚡ gits".cyan().bold(),
        "v0.1.0".dimmed()
    );
}

/// 打印状态表格
pub fn print_status(
    branch: &str,
    summary: &StatusSummary,
    remotes: &[&RemoteConfig],
) {
    // 分支信息
    println!("  {} {}", "分支:".dimmed(), branch.green().bold());
    println!();

    // 工作区状态
    println!("  {}", "工作区状态:".dimmed());
    if summary.is_clean() {
        println!("    {} 工作区干净", "✓".green());
    } else {
        if summary.untracked > 0 {
            println!("    {} 未跟踪文件: {}", "~".yellow(), summary.untracked);
        }
        if summary.modified > 0 {
            println!("    {} 已修改文件: {}", "M".blue(), summary.modified);
        }
        if summary.deleted > 0 {
            println!("    {} 已删除文件: {}", "D".red(), summary.deleted);
        }
        if summary.conflicted > 0 {
            println!("    {} 冲突文件: {}", "!".red().bold(), summary.conflicted);
        }
    }
    println!();

    // 远程仓库表格
    if !remotes.is_empty() {
        let mut table = Table::new();
        table.load_preset(UTF8_FULL);
        table.set_header(vec![
            Cell::new("名称").fg(Color::Cyan),
            Cell::new("URL").fg(Color::Cyan),
            Cell::new("状态").fg(Color::Cyan),
        ]);

        for remote in remotes {
            let status = if remote.enabled {
                Cell::new("✓ 启用").fg(Color::Green)
            } else {
                Cell::new("✗ 禁用").fg(Color::Red)
            };
            table.add_row(vec![
                Cell::new(&remote.name),
                Cell::new(&remote.url),
                status,
            ]);
        }

        println!("  {}", "远程仓库配置:".dimmed());
        println!("{}", table);
    } else {
        println!("  {} 未配置远程仓库，运行 {} 初始化", "!".yellow(), "gits config init".cyan());
    }
}

/// 打印推送结果汇总
pub fn print_push_summary(results: &[crate::git::PushResult]) {
    println!();
    let success_count = results.iter().filter(|r| r.success).count();
    let total = results.len();

    if success_count == total {
        println!(
            "  {} 全部推送成功 ({}/{})",
            "🎉".to_string().green(),
            success_count,
            total
        );
    } else {
        println!(
            "  {} 部分推送失败 ({}/{})",
            "⚠️".to_string().yellow(),
            success_count,
            total
        );
    }
}

/// 打印日志条目
pub fn print_log_entry(
    short_id: &str,
    author: &str,
    time: &str,
    message: &str,
) {
    println!(
        "  {} {} {} {}",
        short_id.yellow(),
        author.cyan(),
        time.dimmed(),
        message
    );
}
