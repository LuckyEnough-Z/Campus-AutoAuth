use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::auth::types::{AuthConfig, AuthState};

pub struct AppState {
    pub monitor_running: Arc<AtomicBool>,
    /// 监控代次：每次启动 +1。心跳循环只服务于自己启动时的代次，
    /// 一旦代次被新的 start 覆盖就主动退出，防止快速「停止→开始」时
    /// 旧循环没来得及退出、与新循环并发运行。
    pub monitor_generation: Arc<AtomicU64>,
    pub current_state: Arc<RwLock<AuthState>>,
    pub config: Arc<RwLock<AuthConfig>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            monitor_running: Arc::new(AtomicBool::new(false)),
            monitor_generation: Arc::new(AtomicU64::new(0)),
            current_state: Arc::new(RwLock::new(AuthState::Init)),
            config: Arc::new(RwLock::new(AuthConfig::default())),
        }
    }

    pub fn is_monitoring(&self) -> bool {
        self.monitor_running.load(Ordering::Relaxed)
    }

    pub fn set_monitoring(&self, running: bool) {
        self.monitor_running.store(running, Ordering::Relaxed);
    }

    /// 开启新一代监控，返回该代次编号
    pub fn next_generation(&self) -> u64 {
        self.monitor_generation.fetch_add(1, Ordering::SeqCst) + 1
    }

    /// 当前最新代次
    pub fn generation(&self) -> u64 {
        self.monitor_generation.load(Ordering::SeqCst)
    }
}
