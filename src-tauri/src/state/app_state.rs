use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::auth::types::{AuthConfig, AuthState};

pub struct AppState {
    pub monitor_running: Arc<AtomicBool>,
    pub current_state: Arc<RwLock<AuthState>>,
    pub config: Arc<RwLock<AuthConfig>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            monitor_running: Arc::new(AtomicBool::new(false)),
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
}
