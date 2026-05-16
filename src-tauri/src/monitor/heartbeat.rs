use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::time::{sleep, Duration};

use crate::auth::protocol;
use crate::auth::types::AuthState;
use crate::state::AppState;
use crate::tray;

pub struct HeartbeatMonitor {
    app: AppHandle,
    state: Arc<AppState>,
}

impl HeartbeatMonitor {
    pub fn new(app: AppHandle, state: Arc<AppState>) -> Self {
        Self { app, state }
    }

    pub async fn start(&self) {
        let app = self.app.clone();
        let state = self.state.clone();

        // 标记监控已启动，并领取本次启动的代次
        state.set_monitoring(true);
        let my_gen = state.next_generation();

        // 发送日志
        let _ = app.emit(
            "log-message",
            serde_json::json!({
                "level": "INFO",
                "message": "心跳监控已启动"
            }),
        );

        // 启动监控循环
        tokio::spawn(async move {
            // no_proxy(): 校园网认证必须直连，避免被环境里的 HTTP_PROXY 劫持
            let client = reqwest::Client::builder()
                .no_proxy()
                .timeout(Duration::from_secs(10))
                .build()
                .unwrap_or_default();

            // 外网连通性探测：每 PROBE_EVERY 次心跳探测 1 次，降低请求频率
            const PROBE_EVERY: u32 = 3;
            let mut probe_counter: u32 = 0;
            let mut last_internet_ok: Option<bool> = None;

            loop {
                // 检查是否应该停止：被显式停止，或已被新一代监控取代
                if !state.is_monitoring() || state.generation() != my_gen {
                    break;
                }

                // 获取配置（每轮重读，让设置改动立即生效）
                let config = state.config.read().await.clone();
                let interval_secs = crate::store::config::load_config(&app)
                    .map(|c| c.interval.clamp(5, 600))
                    .unwrap_or(15);
                let interval = Duration::from_secs(interval_secs);

                // 执行心跳检测
                match protocol::check_status(&client, &config.server_url).await {
                    Ok(info) => {
                        let new_state = info.state.clone();

                        // 更新状态
                        {
                            let mut current = state.current_state.write().await;
                            *current = new_state.clone();
                        }

                        // 外网探测：仅已认证且达到周期时执行；未认证清除上次结果
                        let is_connected = new_state == AuthState::Auth;
                        if is_connected {
                            if probe_counter % PROBE_EVERY == 0 {
                                last_internet_ok = Some(protocol::check_internet(&client).await);
                            }
                            probe_counter = probe_counter.wrapping_add(1);
                        } else {
                            last_internet_ok = None;
                            probe_counter = 0;
                        }

                        // 更新托盘图标 + tooltip（带外网状态）
                        tray::update_tray_icon(&app, is_connected, last_internet_ok);

                        // 发送状态变化事件
                        let _ = app.emit(
                            "auth-state-changed",
                            serde_json::json!({
                                "state": format!("{:?}", new_state),
                                "uid": info.uid,
                                "ip": info.ip,
                                "name": info.name,
                                "internet": last_internet_ok,
                                "message": match new_state {
                                    AuthState::Auth => "已认证",
                                    AuthState::Unauth => "未认证，尝试重新认证...",
                                    AuthState::Uncertain => "状态未知",
                                    AuthState::Init => "初始化中",
                                }
                            }),
                        );

                        // 如果未认证，按 auto_reconnect 开关决定是否自动登录
                        if new_state == AuthState::Unauth {
                            let auto_reconnect = crate::store::config::load_config(&app)
                                .map(|c| c.auto_reconnect)
                                .unwrap_or(true);

                            if !auto_reconnect {
                                let _ = app.emit(
                                    "log-message",
                                    serde_json::json!({
                                        "level": "WARN",
                                        "message": "检测到未认证状态（自动重连已关闭，跳过登录）"
                                    }),
                                );
                                // 跳过自动登录但保留监控
                                for _ in 0..interval.as_secs() {
                                    if !state.is_monitoring() || state.generation() != my_gen {
                                        break;
                                    }
                                    sleep(Duration::from_secs(1)).await;
                                }
                                continue;
                            }

                            let _ = app.emit(
                                "log-message",
                                serde_json::json!({
                                    "level": "WARN",
                                    "message": "检测到未认证状态，正在尝试重新认证..."
                                }),
                            );

                            // 获取IP地址
                            let ip = info.ip.unwrap_or_default();
                            if ip.is_empty() {
                                let _ = app.emit(
                                    "log-message",
                                    serde_json::json!({
                                        "level": "ERROR",
                                        "message": "无法获取IP地址，跳过认证"
                                    }),
                                );
                            } else {
                                match protocol::do_login(&client, &config, &ip).await {
                                    Ok(result) => {
                                        if result.success {
                                            let _ = app.emit(
                                                "log-message",
                                                serde_json::json!({
                                                    "level": "INFO",
                                                    "message": format!("自动认证成功: {}", result.message)
                                                }),
                                            );
                                        } else {
                                            let _ = app.emit(
                                                "log-message",
                                                serde_json::json!({
                                                    "level": "ERROR",
                                                    "message": format!("自动认证失败: {}", result.message)
                                                }),
                                            );
                                        }
                                    }
                                    Err(e) => {
                                        let _ = app.emit(
                                            "log-message",
                                            serde_json::json!({
                                                "level": "ERROR",
                                                "message": format!("认证请求错误: {}", e)
                                            }),
                                        );
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => {
                        let _ = app.emit(
                            "log-message",
                            serde_json::json!({
                                "level": "ERROR",
                                "message": format!("心跳检测失败: {}", e)
                            }),
                        );
                    }
                }

                // 等待下一次检测：拆成 1 秒粒度，使停止信号最多延迟 1 秒生效
                for _ in 0..interval.as_secs() {
                    if !state.is_monitoring() || state.generation() != my_gen {
                        break;
                    }
                    sleep(Duration::from_secs(1)).await;
                }
            }

            // 仅当退出原因是"被显式停止"（而非被新一代取代）才报停止，
            // 否则新旧两代会各报一次"已停止/已启动"造成日志噪音
            if state.generation() == my_gen {
                let _ = app.emit(
                    "log-message",
                    serde_json::json!({
                        "level": "INFO",
                        "message": "心跳监控已停止"
                    }),
                );
            }
        });
    }
}
