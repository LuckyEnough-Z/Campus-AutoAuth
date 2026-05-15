use encoding_rs::GBK;
use regex::Regex;
use reqwest::Client;
use serde_json::Value;
use std::time::Duration;

use super::types::{AuthConfig, AuthResult, AuthState, AuthStateInfo};

/// 微软 NCSI 探测端点 —— Windows 系统自带，几乎无风控
const CONNECTIVITY_PROBE: &str = "http://www.msftconnecttest.com/connecttest.txt";
const CONNECTIVITY_EXPECT: &str = "Microsoft Connect Test";

/// 探测外网连通性：HEAD 探测一个固定文本端点，3 秒超时
/// true = 真能上外网，false = 认证服务器可达但出口不通
pub async fn check_internet(client: &Client) -> bool {
    match client
        .get(CONNECTIVITY_PROBE)
        .timeout(Duration::from_secs(3))
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => match resp.text().await {
            Ok(text) => text.trim() == CONNECTIVITY_EXPECT,
            Err(_) => false,
        },
        _ => false,
    }
}

const PC_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";
const MOBILE_USER_AGENT: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 16_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/16.0 Mobile/15E148 Safari/604.1";

/// 解析JSONP响应
fn parse_jsonp(jsonp: &str) -> Result<Value, String> {
    let re = Regex::new(r"dr\d+\((.*)\);?").map_err(|e| format!("正则表达式错误: {}", e))?;
    let caps = re
        .captures(jsonp)
        .ok_or_else(|| "无法解析JSONP响应".to_string())?;
    let json_str = caps.get(1).map(|m| m.as_str()).unwrap_or("{}");
    serde_json::from_str(json_str).map_err(|e| format!("JSON解析错误: {}", e))
}

/// 查询认证状态
pub async fn check_status(client: &Client, server_url: &str) -> Result<AuthStateInfo, String> {
    let url = format!(
        "{}/drcom/chkstatus?callback=dr1002&jsVersion=4.X&v=5505&lang=zh",
        server_url.replace(":801", "")
    );

    let response = client
        .get(&url)
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
        .map_err(|e| format!("请求失败: {}", e))?;

    let bytes = response
        .bytes()
        .await
        .map_err(|e| format!("读取响应失败: {}", e))?;

    // 尝试GBK解码（GBK是GB2312的超集），失败则尝试UTF-8
    let text = {
        let (decoded, _, had_errors) = GBK.decode(&bytes);
        if had_errors {
            String::from_utf8_lossy(&bytes).to_string()
        } else {
            decoded.to_string()
        }
    };

    let json = parse_jsonp(&text)?;

    // 判断认证状态
    if let Some(uid) = json.get("uid").and_then(|v| v.as_str()) {
        if !uid.is_empty() {
            return Ok(AuthStateInfo {
                state: AuthState::Auth,
                uid: Some(uid.to_string()),
                ip: json
                    .get("v46ip")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string()),
                name: json
                    .get("NID")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string()),
            });
        }
    }

    Ok(AuthStateInfo {
        state: AuthState::Unauth,
        uid: None,
        ip: json
            .get("v46ip")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        name: None,
    })
}

/// 执行登录认证
pub async fn do_login(
    client: &Client,
    config: &AuthConfig,
    ip: &str,
) -> Result<AuthResult, String> {
    let isp_suffix = config.isp.suffix();
    let account_with_isp = format!("{}{}", config.account, isp_suffix);

    let url = format!(
        "{}/eportal/portal/login?callback=dr1004&login_method=1&user_account=%2C0%2C{}&user_password={}&wlan_user_ip={}&wlan_user_ipv6=&wlan_user_mac=000000000000&wlan_ac_ip=&wlan_ac_name=&term_ua={}&term_type=1&jsVersion=4.2.2&terminal_type=1&lang=zh-cn&v=1176",
        config.server_url,
        urlencoding::encode(&account_with_isp),
        urlencoding::encode(&config.password),
        ip,
        urlencoding::encode(PC_USER_AGENT)
    );

    let response = client
        .get(&url)
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
        .map_err(|e| format!("请求失败: {}", e))?;

    let text = response
        .text()
        .await
        .map_err(|e| format!("读取响应失败: {}", e))?;

    let json = parse_jsonp(&text)?;

    let result = json.get("result").and_then(|v| v.as_i64()).unwrap_or(0);
    let msg = json
        .get("msg")
        .and_then(|v| v.as_str())
        .unwrap_or("未知错误");

    if result == 1 {
        Ok(AuthResult {
            success: true,
            message: "认证成功".to_string(),
            ip: ip.to_string(),
        })
    } else {
        Ok(AuthResult {
            success: false,
            message: msg.to_string(),
            ip: ip.to_string(),
        })
    }
}

/// 执行登出
pub async fn do_logout(client: &Client, config: &AuthConfig, ip: &str) -> Result<String, String> {
    // 尝试MAC解绑
    let int_ip = ip_to_int(ip)?;
    let url = format!(
        "{}/eportal/portal/mac/unbind?callback=dr1002&user_account={}&wlan_user_mac=000000000000&wlan_user_ip={}&jsVersion=4.2.2&v=6024&lang=zh",
        config.server_url,
        urlencoding::encode(&config.account),
        int_ip
    );

    let response = client
        .get(&url)
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
        .map_err(|e| format!("请求失败: {}", e))?;

    let text = response
        .text()
        .await
        .map_err(|e| format!("读取响应失败: {}", e))?;

    if text.contains("解绑终端MAC成功") {
        return Ok("登出成功（MAC解绑）".to_string());
    }

    // 如果MAC解绑失败，尝试传统注销
    let url = format!("{}/eportal/portal/logout", config.server_url);
    let response = client
        .get(&url)
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
        .map_err(|e| format!("请求失败: {}", e))?;

    let text = response
        .text()
        .await
        .map_err(|e| format!("读取响应失败: {}", e))?;

    if text.contains("Radius注销成功") {
        Ok("登出成功（Radius注销）".to_string())
    } else {
        Ok("登出完成".to_string())
    }
}

/// IP地址转整数
fn ip_to_int(ip: &str) -> Result<u32, String> {
    let parts: Vec<&str> = ip.split('.').collect();
    if parts.len() != 4 {
        return Err("无效的IP地址格式".to_string());
    }

    let mut result: u32 = 0;
    for (i, part) in parts.iter().enumerate() {
        let octet: u32 = part
            .parse()
            .map_err(|_| format!("无效的IP地址段: {}", part))?;
        result |= octet << (24 - i * 8);
    }

    Ok(result)
}
