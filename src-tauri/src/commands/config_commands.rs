use tauri::AppHandle;

use crate::store::config::{self, AppConfig, AppSettings};

#[tauri::command]
pub async fn load_config(app: AppHandle) -> Result<AppConfig, String> {
    config::load_config(&app)
}

#[tauri::command]
pub async fn save_config(app: AppHandle, config: AppConfig) -> Result<(), String> {
    config::save_config(&app, &config)
}

#[tauri::command]
pub async fn save_credential(account: String, password: String) -> Result<(), String> {
    config::save_credential(&account, &password)
}

#[tauri::command]
pub async fn load_credential(account: String) -> Result<String, String> {
    config::load_credential(&account)
}

#[tauri::command]
pub async fn load_settings(app: AppHandle) -> Result<AppConfig, String> {
    let mut cfg = config::load_config(&app)?;
    // 用注册表实际状态校准 auto_start —— 用户可能在系统层手动改过自启动项，
    // 以注册表为准，避免设置面板显示与实际不一致
    cfg.auto_start = crate::autostart::is_autostart_enabled();
    Ok(cfg)
}

/// 仅更新设置面板的 4 个字段，保留账号/密码/运营商
#[tauri::command]
pub async fn save_settings(app: AppHandle, settings: AppSettings) -> Result<(), String> {
    let mut current = config::load_config(&app).unwrap_or_default();
    let prev_auto_start = current.auto_start;
    current.auto_start = settings.auto_start;
    current.auto_reconnect = settings.auto_reconnect;
    current.interval = settings.interval;
    current.minimize_to_tray = settings.minimize_to_tray;

    // 自启动开关变化时同步到 HKCU\Run 注册表
    if prev_auto_start != settings.auto_start {
        crate::autostart::set_autostart(settings.auto_start)?;
    }

    config::save_config(&app, &current)
}
