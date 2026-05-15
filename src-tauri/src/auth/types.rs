use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
    pub server_url: String,
    pub account: String,
    pub password: String,
    pub isp: Isp,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Isp {
    Campus,
    Telecom,
    Cmcc,
    Unicom,
}

impl Isp {
    pub fn suffix(&self) -> &str {
        match self {
            Isp::Campus => "",
            Isp::Telecom => "@telecom",
            Isp::Cmcc => "@cmcc",
            Isp::Unicom => "@unicom",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum AuthState {
    Init,
    Auth,
    Unauth,
    Uncertain,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthResult {
    pub success: bool,
    pub message: String,
    pub ip: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthStateInfo {
    pub state: AuthState,
    pub uid: Option<String>,
    pub ip: Option<String>,
    pub name: Option<String>,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            server_url: "http://login.cqu.edu.cn:801".to_string(),
            account: String::new(),
            password: String::new(),
            isp: Isp::Campus,
        }
    }
}
