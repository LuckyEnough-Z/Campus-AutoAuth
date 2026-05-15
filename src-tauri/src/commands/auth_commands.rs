use std::sync::Arc;
use tauri::{Emitter, State};

use crate::auth::ip_detect;
use crate::auth::protocol;
use crate::auth::types::{AuthConfig, AuthResult, AuthStateInfo};
use crate::monitor::HeartbeatMonitor;
use crate::state::AppState;

#[tauri::command]
pub async fn get_local_ip() -> Result<String, String> {
    ip_detect::detect_local_ip()
}

#[tauri::command]
pub async fn check_auth_status(config: AuthConfig) -> Result<AuthStateInfo, String> {
    let client = reqwest::Client::builder()
        .no_proxy()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("创建HTTP客户端失败: {}", e))?;

    protocol::check_status(&client, &config.server_url).await
}

#[tauri::command]
pub async fn do_login(
    app: tauri::AppHandle,
    state: State<'_, Arc<AppState>>,
    config: AuthConfig,
) -> Result<AuthResult, String> {
    // 获取IP地址
    let ip = ip_detect::detect_local_ip()?;

    // 更新配置
    {
        let mut current_config = state.config.write().await;
        *current_config = config.clone();
    }

    let client = reqwest::Client::builder()
        .no_proxy()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("创建HTTP客户端失败: {}", e))?;

    let result = protocol::do_login(&client, &config, &ip).await?;

    // 发送日志
    let _ = app.emit(
        "log-message",
        serde_json::json!({
            "level": if result.success { "INFO" } else { "ERROR" },
            "message": format!("认证结果: {}", result.message)
        }),
    );

    // 登录尝试后立刻探测当前状态并广播给前端 —— 否则未启动监控时
    // 前端 StatusPanel 永远收不到 auth-state-changed，会卡在"初始化中"
    if let Ok(info) = protocol::check_status(&client, &config.server_url).await {
        {
            let mut current = state.current_state.write().await;
            *current = info.state.clone();
        }
        let is_connected = info.state == crate::auth::types::AuthState::Auth;
        // 已认证时顺便探测一次外网，避免前端"已认证·在线"瞬间退化为"已认证"
        let internet_ok = if is_connected {
            Some(protocol::check_internet(&client).await)
        } else {
            None
        };
        crate::tray::update_tray_icon(&app, is_connected, internet_ok);
        let _ = app.emit(
            "auth-state-changed",
            serde_json::json!({
                "state": format!("{:?}", info.state),
                "uid": info.uid,
                "ip": info.ip,
                "name": info.name,
                "internet": internet_ok,
                "message": match info.state {
                    crate::auth::types::AuthState::Auth => "已认证",
                    crate::auth::types::AuthState::Unauth => "未认证",
                    crate::auth::types::AuthState::Uncertain => "状态未知",
                    crate::auth::types::AuthState::Init => "初始化中",
                }
            }),
        );
    }

    Ok(result)
}

#[tauri::command]
pub async fn do_logout(
    app: tauri::AppHandle,
    state: State<'_, Arc<AppState>>,
) -> Result<String, String> {
    let ip = ip_detect::detect_local_ip()?;
    let config = state.config.read().await.clone();

    let client = reqwest::Client::builder()
        .no_proxy()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("创建HTTP客户端失败: {}", e))?;

    let result = protocol::do_logout(&client, &config, &ip).await?;

    // 发送日志
    let _ = app.emit(
        "log-message",
        serde_json::json!({
            "level": "INFO",
            "message": result.clone()
        }),
    );

    // 登出后立刻把状态广播为未认证，让前端不再卡在旧状态
    {
        let mut current = state.current_state.write().await;
        *current = crate::auth::types::AuthState::Unauth;
    }
    crate::tray::update_tray_icon(&app, false, None);
    let _ = app.emit(
        "auth-state-changed",
        serde_json::json!({
            "state": "Unauth",
            "uid": serde_json::Value::Null,
            "ip": ip,
            "name": serde_json::Value::Null,
            "internet": serde_json::Value::Null,
            "message": "已登出"
        }),
    );

    Ok(result)
}

#[tauri::command]
pub async fn start_monitor(
    app: tauri::AppHandle,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    if state.is_monitoring() {
        return Ok(());
    }

    // 从存储中加载配置到全局状态
    let saved_config = crate::store::config::load_config(&app)?;

    {
        let mut current_config = state.config.write().await;
        current_config.account = saved_config.account.clone();
        current_config.password = saved_config.password.clone();
        current_config.server_url = "http://login.cqu.edu.cn:801".to_string();
        current_config.isp = match saved_config.isp.as_str() {
            "telecom" => crate::auth::types::Isp::Telecom,
            "cmcc" => crate::auth::types::Isp::Cmcc,
            "unicom" => crate::auth::types::Isp::Unicom,
            _ => crate::auth::types::Isp::Campus,
        };
    }

    let _ = app.emit(
        "log-message",
        serde_json::json!({
            "level": "INFO",
            "message": format!("已加载配置，账号: {}", saved_config.account)
        }),
    );

    // 启动监控时更新托盘：菜单文字改为"停止监控"，图标保持灰色（等认证成功后变绿）
    crate::tray::update_tray_state(&app, true, false);

    // 广播 monitor 开关状态，让 StatusPanel 立即更新（不必等第一次心跳）
    let _ = app.emit("monitor-toggle", true);

    let monitor = HeartbeatMonitor::new(app.clone(), state.inner().clone());
    monitor.start().await;

    Ok(())
}

#[tauri::command]
pub async fn stop_monitor(app: tauri::AppHandle, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    state.set_monitoring(false);
    // 停止监控时：菜单文字改回"开始监控"，图标变灰色
    crate::tray::update_tray_state(&app, false, false);
    let _ = app.emit("monitor-toggle", false);
    Ok(())
}

#[tauri::command]
pub async fn update_tray_state(
    app: tauri::AppHandle,
    is_monitoring: bool,
    is_connected: bool,
) -> Result<(), String> {
    crate::tray::update_tray_state(&app, is_monitoring, is_connected);
    Ok(())
}
