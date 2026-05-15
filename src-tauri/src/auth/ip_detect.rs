use local_ip_address::list_afinet_netifas;

/// 获取本机内网IP地址
pub fn detect_local_ip() -> Result<String, String> {
    let netifs = list_afinet_netifas().map_err(|e| format!("获取网络接口失败: {}", e))?;

    // 优先查找内网IP地址段
    let mut candidates = Vec::new();

    for (_, ip) in netifs {
        if let std::net::IpAddr::V4(ipv4) = ip {
            let octets = ipv4.octets();

            // 排除回环地址
            if octets[0] == 127 {
                continue;
            }

            // 排除链路本地地址
            if octets[0] == 169 && octets[1] == 254 {
                continue;
            }

            // 检查是否为内网地址
            let is_private = match octets[0] {
                10 => true,
                172 => octets[1] >= 16 && octets[1] <= 31,
                192 => octets[1] == 168,
                _ => false,
            };

            if is_private {
                // 优先返回 10.x.x.x 段（校园网常用）
                let priority = if octets[0] == 10 { 0 } else { 1 };
                candidates.push((priority, ipv4.to_string()));
            }
        }
    }

    // 按优先级排序
    candidates.sort_by_key(|(p, _)| *p);

    candidates
        .first()
        .map(|(_, ip)| ip.clone())
        .ok_or_else(|| "未找到有效的内网IP地址".to_string())
}
