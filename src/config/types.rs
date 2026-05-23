use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 远程仓库配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteConfig {
    /// 远程仓库名称（如 github、cnb）
    pub name: String,
    /// 远程仓库 URL
    pub url: String,
    /// 是否启用
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

/// 全局设置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// 默认推送分支
    #[serde(default = "default_branch")]
    pub default_branch: String,
    /// 是否并行推送
    #[serde(default)]
    pub parallel_push: bool,
    /// 推送前是否自动 fetch
    #[serde(default = "default_true")]
    pub auto_fetch: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            default_branch: default_branch(),
            parallel_push: false,
            auto_fetch: true,
        }
    }
}

fn default_branch() -> String {
    "main".to_string()
}

/// 完整配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub remotes: Vec<RemoteConfig>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            settings: Settings::default(),
            remotes: Vec::new(),
        }
    }
}

impl Config {
    /// 获取项目级配置文件路径 (.gits.toml)
    pub fn project_config_path() -> Option<PathBuf> {
        let path = PathBuf::from(".gits.toml");
        if path.exists() {
            Some(path)
        } else {
            None
        }
    }

    /// 获取全局配置文件路径 (~/.gits/config.toml)
    pub fn global_config_path() -> Option<PathBuf> {
        dirs::home_dir().map(|h| h.join(".gits").join("config.toml"))
    }

    /// 获取启用的远程仓库列表
    pub fn enabled_remotes(&self) -> Vec<&RemoteConfig> {
        self.remotes.iter().filter(|r| r.enabled).collect()
    }

    /// 根据名称查找远程仓库
    pub fn find_remote(&self, name: &str) -> Option<&RemoteConfig> {
        self.remotes.iter().find(|r| r.name == name)
    }
}
