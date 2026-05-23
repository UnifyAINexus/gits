mod cli;
mod config;
mod git;
mod utils;

use clap::Parser;
use colored::*;
use cli::Cli;

fn main() {
    let cli = Cli::parse();

    if let Err(e) = cli::commands::execute(cli.command) {
        eprintln!("\n  {} {:#}", "错误:".red().bold(), e);
        std::process::exit(1);
    }
}
