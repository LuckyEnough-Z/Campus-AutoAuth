use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub account: String,
    #[serde(default)]
    pub password: String,
    #[serde(default = "default_isp")]
    pub isp: String,
    #[serde(default)]
    pub auto_start: bool,
    #[serde(default = "default_true")]
    pub auto_reconnect: bool,
    #[serde(default = "default_interval")]
    pub interval: u64,
    #[serde(default = "default_true")]
    pub minimize_to_tray: bool,
}

/// 仅承载设置对话框 4 个字段，避免覆盖 account/password/isp
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub auto_start: bool,
    pub auto_reconnect: bool,
    pub interval: u64,
    pub minimize_to_tray: bool,
}

fn default_isp() -> String {
    "campus".to_string()
}

fn default_true() -> bool {
    true
}

fn default_interval() -> u64 {
    15
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            account: String::new(),
            password: String::new(),
            isp: "campus".to_string(),
            auto_start: false,
            auto_reconnect: true,
            interval: 15,
            minimize_to_tray: true,
        }
    }
}

fn get_config_path(app: &AppHandle) -> Result<PathBuf, String> {
    let config_dir = app
        .path()
        .app_config_dir()
        .map_err(|e| format!("获取配置目录失败: {}", e))?;

    fs::create_dir_all(&config_dir).map_err(|e| format!("创建配置目录失败: {}", e))?;

    Ok(config_dir.join("config.json"))
}

pub fn load_config(app: &AppHandle) -> Result<AppConfig, String> {
    let path = get_config_path(app)?;

    if !path.exists() {
        return Ok(AppConfig::default());
    }

    let content = fs::read_to_string(&path).map_err(|e| format!("读取配置文件失败: {}", e))?;

    serde_json::from_str(&content).map_err(|e| format!("解析配置文件失败: {}", e))
}

pub fn save_config(app: &AppHandle, config: &AppConfig) -> Result<(), String> {
    let path = get_config_path(app)?;
    let content =
        serde_json::to_string_pretty(config).map_err(|e| format!("序列化配置失败: {}", e))?;

    fs::write(&path, content).map_err(|e| format!("写入配置文件失败: {}", e))?;

    Ok(())
}

/// 兼容旧接口 - 直接返回空字符串
pub fn save_credential(_account: &str, _password: &str) -> Result<(), String> {
    Ok(())
}

/// 兼容旧接口 - 直接返回空字符串
pub fn load_credential(_account: &str) -> Result<String, String> {
    Ok(String::new())
}
