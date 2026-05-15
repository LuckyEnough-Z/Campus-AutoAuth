use std::sync::OnceLock;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager,
};

// 全局存储菜单项引用，方便后续更新文字
static MONITOR_ITEM: OnceLock<MenuItem<tauri::Wry>> = OnceLock::new();

pub fn create_tray(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let show_item = MenuItem::with_id(app, "show", "显示主窗口", true, None::<&str>)?;
    let monitor_item = MenuItem::with_id(app, "monitor", "开始监控", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&show_item, &monitor_item, &quit_item])?;

    let icon_bytes = include_bytes!("../../icons/tray-disconnected.png").to_vec();
    let icon = tauri::image::Image::from_bytes(&icon_bytes)?;

    let _tray = TrayIconBuilder::with_id("main")
        .icon(icon)
        .icon_as_template(false)
        .tooltip("CQU网络自动认证 · 监控未启动")
        .menu(&menu)
        // 关键：菜单只在右键时弹出（Windows 系统默认行为）；
        // 默认 true 会让左键也弹菜单，导致用户右键时菜单"闪一下"被覆盖
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id.as_ref() {
            "show" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            "monitor" => {
                let _ = app.emit("tray-monitor-toggle", ());
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
        })
        .build(app)?;

    // 保存菜单项引用
    let _ = MONITOR_ITEM.set(monitor_item);

    Ok(())
}

/// 更新托盘状态：菜单文字 + 图标 + tooltip
pub fn update_tray_state(app: &AppHandle, is_monitoring: bool, is_connected: bool) {
    // 更新菜单文字
    if let Some(item) = MONITOR_ITEM.get() {
        let text = if is_monitoring { "停止监控" } else { "开始监控" };
        let _ = item.set_text(text);
    }

    // 更新图标
    update_tray_icon(app, is_connected, None);

    // 同步 tooltip，反映监控开关状态
    if !is_monitoring {
        if let Some(tray) = app.tray_by_id("main") {
            let _ = tray.set_tooltip(Some("CQU网络自动认证 · 监控未启动"));
        }
    }
}

/// 更新托盘图标 + tooltip
/// internet_ok=None 表示尚未探测；Some(true)=外网在线；Some(false)=外网不通
pub fn update_tray_icon(app: &AppHandle, is_connected: bool, internet_ok: Option<bool>) {
    if let Some(tray) = app.tray_by_id("main") {
        let icon_bytes = if is_connected {
            include_bytes!("../../icons/tray-connected.png").to_vec()
        } else {
            include_bytes!("../../icons/tray-disconnected.png").to_vec()
        };
        if let Ok(icon) = tauri::image::Image::from_bytes(&icon_bytes) {
            let _ = tray.set_icon(Some(icon));
        }

        let tooltip = if is_connected {
            match internet_ok {
                Some(true) => "CQU网络自动认证 · 已认证 · 外网在线",
                Some(false) => "CQU网络自动认证 · 已认证 · 外网不通",
                None => "CQU网络自动认证 · 已认证",
            }
        } else {
            "CQU网络自动认证 · 未认证"
        };
        let _ = tray.set_tooltip(Some(tooltip));
    }
}
