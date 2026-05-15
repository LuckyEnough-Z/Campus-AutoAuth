mod auth;
mod autostart;
mod commands;
mod monitor;
mod state;
mod store;
mod tray;

use state::AppState;
use std::sync::Arc;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            // 初始化日志插件
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            // 创建全局状态
            let app_state = Arc::new(AppState::new());
            app.manage(app_state);

            // 创建系统托盘
            tray::create_tray(app.handle())?;

            // 设置窗口关闭事件处理
            if let Some(window) = app.get_webview_window("main") {
                let app_handle = app.handle().clone();
                window.on_window_event(move |event| {
                    let minimize_to_tray = crate::store::config::load_config(&app_handle)
                        .map(|config| config.minimize_to_tray)
                        .unwrap_or(true);

                    if !minimize_to_tray {
                        return;
                    }

                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        // 检查是否应该最小化到托盘
                        let _state = app_handle.state::<Arc<AppState>>();
                        // 默认最小化到托盘
                        api.prevent_close();
                        if let Some(win) = app_handle.get_webview_window("main") {
                            let _ = win.hide();
                        }
                    }
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_local_ip,
            commands::check_auth_status,
            commands::do_login,
            commands::do_logout,
            commands::start_monitor,
            commands::stop_monitor,
            commands::update_tray_state,
            commands::load_config,
            commands::save_config,
            commands::save_credential,
            commands::load_credential,
            commands::load_settings,
            commands::save_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
