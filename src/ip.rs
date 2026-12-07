use crate::config::Config;
use std::net::{IpAddr, Ipv4Addr, UdpSocket};

/// 默认路由出口 IP：向外部地址 connect 一个 UDP 套接字（不实际发包）。
fn default_route_ip() -> Option<Ipv4Addr> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("8.8.8.8:80").ok()?;
    match s.local_addr().ok()?.ip() {
        IpAddr::V4(v) if !v.is_loopback() && !v.is_unspecified() => Some(v),
        _ => None,
    }
}

/// 选择本机局域网 IP：配置的前缀优先 > 默认路由 > 任意私有地址。
pub fn local_ip(cfg: &Config) -> Option<Ipv4Addr> {
    let all: Vec<Ipv4Addr> = local_ip_address::list_afinet_netifas()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(_, ip)| match ip {
            IpAddr::V4(v) if v.is_private() => Some(v),
            _ => None,
        })
        .collect();
    for prefix in &cfg.ip_prefer {
        if let Some(ip) = all.iter().find(|ip| ip.to_string().starts_with(prefix.as_str())) {
            return Some(*ip);
        }
    }
    default_route_ip().or_else(|| all.first().copied())
}

/// "57" 或 "57:5555" -> "192.168.5.57[:5555]"；其它输入返回 None。
pub fn expand(arg: &str, cfg: &Config) -> Option<String> {
    let (host, port) = match arg.split_once(':') {
        Some((h, p)) => (h, Some(p)),
        None => (arg, None),
    };
    if host.is_empty() || host.len() > 3 || !host.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if port.is_some_and(|p| p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit())) {
        return None;
    }
    let last: u8 = host.parse().ok()?;
    let o = local_ip(cfg)?.octets();
    let ip = Ipv4Addr::new(o[0], o[1], o[2], last);
    Some(match port {
        Some(p) => format!("{ip}:{p}"),
        None => ip.to_string(),
    })
}
