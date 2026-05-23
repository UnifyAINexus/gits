pub mod types;

use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;

pub use types::{Config, RemoteConfig, Settings};

/// 从文件加载配置
pub fn load_config(path: &PathBuf) -> Result<Config> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("无法读取配置文件: {}", path.display()))?;
    let config: Config = toml::from_str(&content)
        .with_context(|| format!("无法解析配置文件: {}", path.display()))?;
    Ok(config)
}

/// 加载配置（优先项目级，其次全局级）
pub fn load() -> Result<Config> {
    if let Some(path) = Config::project_config_path() {
        return load_config(&path);
    }
    if let Some(path) = Config::global_config_path() {
        if path.exists() {
            return load_config(&path);
        }
    }
    Ok(Config::default())
}

/// 保存配置到文件
pub fn save(config: &Config, path: &PathBuf) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("无法创建目录: {}", parent.display()))?;
    }
    let content = toml::to_string_pretty(config)
        .context("无法序列化配置")?;
    fs::write(path, content)
        .with_context(|| format!("无法写入配置文件: {}", path.display()))?;
    Ok(())
}

/// 初始化项目配置文件
pub fn init_project_config() -> Result<PathBuf> {
    let path = PathBuf::from(".gits.toml");
    if path.exists() {
        anyhow::bail!("配置文件已存在: .gits.toml");
    }
    let config = Config {
        settings: Settings::default(),
        remotes: vec![
            RemoteConfig {
                name: "github".to_string(),
                url: "git@github.com:username/repo.git".to_string(),
                enabled: true,
            },
            RemoteConfig {
                name: "cnb".to_string(),
                url: "git@cnb.cool:username/repo.git".to_string(),
                enabled: true,
            },
        ],
    };
    save(&config, &path)?;
    Ok(path)
}
