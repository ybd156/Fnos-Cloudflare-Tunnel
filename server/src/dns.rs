//! DNS route verification (DoH), route repair via cloudflared, and origin reachability probing.
use crate::state::{AppState, DnsReport, OriginCheck};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::net::TcpStream;

fn client() -> &'static reqwest::Client {
    static C: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    C.get_or_init(|| reqwest::Client::builder().timeout(Duration::from_secs(6)).user_agent("fncfd-rust").build().unwrap_or_else(|_| reqwest::Client::new()))
}

async fn cname_of(host: &str) -> Result<Vec<String>, String> {
    let mut last = String::from("no answer");
    for base in ["https://cloudflare-dns.com/dns-query", "https://dns.google/resolve"] {
        let r = client().get(base).query(&[("name", host), ("type", "CNAME")]).header("accept", "application/dns-json").send().await;
        match r {
            Ok(resp) => match resp.json::<serde_json::Value>().await {
                Ok(v) => {
                    let mut out = Vec::new();
                    if let Some(ans) = v.get("Answer").and_then(|a| a.as_array()) {
                        for a in ans {
                            if let Some(d) = a.get("data").and_then(|d| d.as_str()) { out.push(d.trim_end_matches('.').to_lowercase()); }
                        }
                    }
                    return Ok(out);
                }
                Err(e) => last = format!("响应解析失败：{e}"),
            },
            Err(e) => last = format!("请求失败：{e}"),
        }
    }
    Err(last)
}

fn target_of(st: &AppState, id: &str) -> Option<String> {
    let t = st.tunnel(id)?;
    if t.kind != "local" { return None; }
    let tid = if !t.tunnel_id.is_empty() { t.tunnel_id.clone() } else { crate::cloudflared::decode_token(&t.token).map(|x| x.1).unwrap_or_default() };
    if tid.is_empty() { return None; }
    Some(format!("{}.cfargotunnel.com", tid.to_lowercase()))
}

pub async fn check(st: &Arc<AppState>, id: &str) -> DnsReport {
    let t = match st.tunnel(id) { Some(t) => t, None => return DnsReport { status: "failed".into(), message: "隧道不存在".into(), ..Default::default() } };
    let target = match target_of(st, id) { Some(x) => x, None => return DnsReport { status: "skipped".into(), message: "未关联 Cloudflare 隧道 ID，无法检查 DNS".into(), ..Default::default() } };
    let hosts: Vec<String> = t.ingress.iter().map(|r| r.hostname.clone()).filter(|h| !h.is_empty() && !h.starts_with("*.")).collect();
    if hosts.is_empty() { return DnsReport { status: "skipped".into(), message: "没有需要检查的域名".into(), ..Default::default() }; }
    let mut rep = DnsReport { status: "ok".into(), ..Default::default() };
    for h in hosts {
        match cname_of(&h).await {
            Ok(list) if list.iter().any(|d| d == &target) => rep.already_ok.push(h),
            Ok(_) => { rep.status = "failed".into(); rep.failed.push(h); }
            Err(_) => { rep.status = "failed".into(); rep.failed.push(h); }
        }
    }
    rep.message = if rep.failed.is_empty() { format!("{} 个域名均已正确指向隧道", rep.already_ok.len()) } else { format!("{} 个域名正确，{} 个未指向本隧道", rep.already_ok.len(), rep.failed.len()) };
    let mut rts = st.runtimes.lock().unwrap();
    rts.entry(id.to_string()).or_default().dns = rep.clone();
    drop(rts);
    st.dirty("tunnels");
    rep
}

fn route_dns_args(reference: &str, host: &str) -> Vec<String> {
    // --overwrite-dns replaces an existing A / AAAA / CNAME with the tunnel CNAME;
    // without it cloudflared fails with code 1003 when the host already exists.
    vec!["tunnel".into(), "route".into(), "dns".into(), "--overwrite-dns".into(), reference.into(), host.into()]
}

/// Ensure every hostname has a CNAME to the tunnel; route the missing ones with cloudflared.
pub async fn ensure(st: &Arc<AppState>, id: &str) -> DnsReport {
    let rep = check(st, id).await;
    if rep.failed.is_empty() || rep.status != "failed" { return rep; }
    let t = match st.tunnel(id) { Some(t) => t, None => return rep };
    let bin = st.paths.active_cf_bin();
    let mut out = DnsReport { status: "ok".into(), ..rep.clone() };
    out.routed.clear(); out.failed.clear();
    for h in &rep.failed {
        let reference = if !t.tunnel_name.is_empty() { t.tunnel_name.clone() } else if !t.tunnel_id.is_empty() { t.tunnel_id.clone() } else { t.id.clone() };
        let args = route_dns_args(&reference, h);
        match crate::cloudflared::run_quick(&st.paths, &bin, &args, 30).await {
            Ok(r) if r.ok => { out.routed.push(h.clone()); st.app("INFO", &format!("DNS 路由已添加：{h} → {}", t.tunnel_id)); }
            Ok(r) => { out.failed.push(h.clone()); out.status = "failed".into(); st.app("WARN", &format!("DNS 路由失败 {h}：{}", r.stderr.lines().last().unwrap_or(""))) ; }
            Err(e) => { out.failed.push(h.clone()); out.status = "failed".into(); st.app("WARN", &format!("DNS 路由失败 {h}：{e}")); }
        }
    }
    if out.failed.is_empty() { out.message = format!("{} 个域名已就绪（新增 {} 条路由）", out.already_ok.len() + out.routed.len(), out.routed.len()); }
    else { out.message = format!("{} 个域名已就绪，{} 个添加失败", out.already_ok.len() + out.routed.len(), out.failed.len()); }
    let mut rts = st.runtimes.lock().unwrap();
    rts.entry(id.to_string()).or_default().dns = out.clone();
    drop(rts);
    st.dirty("tunnels");
    out
}

fn host_port(service: &str) -> Option<(String, u16)> {
    if service.starts_with("http_status:") || service.starts_with("unix:") || matches!(service, "hello-world" | "bastion") { return None; }
    let (scheme, rest) = match service.split_once("://") { Some(x) => x, None => ("http", service) };
    let default_port = match scheme { "https" | "tls" | "wss" => 443, "http" | "ws" => 80, "tcp" | "ssh" | "rdp" => 0, _ => return None };
    let authority = rest.split('/').next().unwrap_or("");
    let authority = authority.rsplit('@').next().unwrap_or(authority);
    if authority.is_empty() { return None; }
    let (host, port) = if let Some(stripped) = authority.strip_prefix('[') {
        let (h, tail) = stripped.split_once(']')?;
        let p = tail.strip_prefix(':').and_then(|x| x.parse::<u16>().ok()).unwrap_or(default_port);
        (h.to_string(), p)
    } else if let Some((h, p)) = authority.rsplit_once(':') {
        match p.parse::<u16>() { Ok(p) => (h.to_string(), p), Err(_) => (authority.to_string(), default_port) }
    } else { (authority.to_string(), default_port) };
    if port == 0 || host.is_empty() { return None; }
    Some((host, port))
}

pub async fn probe(st: &Arc<AppState>, id: &str) -> Vec<OriginCheck> {
    let t = match st.tunnel(id) { Some(t) => t, None => return Vec::new() };
    let mut out = Vec::new();
    for r in &t.ingress {
        if r.service.is_empty() { continue; }
        let start = Instant::now();
        let res = match host_port(&r.service) {
            Some((h, p)) => match tokio::time::timeout(Duration::from_secs(2), TcpStream::connect((h.as_str(), p))).await {
                Ok(Ok(_)) => Ok(()),
                Ok(Err(e)) => Err(format!("连接失败：{e}")),
                Err(_) => Err("连接超时（2 秒）".into()),
            },
            None => Err("不支持的源站地址".into()),
        };
        let ms = start.elapsed().as_millis() as u64;
        let (ok, error) = match res { Ok(_) => (true, String::new()), Err(e) => (false, e) };
        out.push(OriginCheck { hostname: r.hostname.clone(), service: r.service.clone(), ok, error, ms });
    }
    {
        let mut rts = st.runtimes.lock().unwrap();
        let rt = rts.entry(id.to_string()).or_default();
        rt.origins = out.clone();
        rt.origins_at = Some(crate::paths::now_iso());
    }
    let reachable = out.iter().filter(|o| o.ok).count();
    st.app("INFO", &format!("probe origins {id}: {reachable}/{} reachable", out.len()));
    st.dirty("tunnels");
    out
}

pub async fn netcheck() -> serde_json::Value {
    let mut checks: Vec<serde_json::Value> = Vec::new();
    // DNS
    let t0 = Instant::now();
    match tokio::time::timeout(Duration::from_secs(4), tokio::net::lookup_host("api.cloudflare.com:443")).await {
        Ok(Ok(addrs)) => { let v: Vec<_> = addrs.collect(); let ip = v.first().map(|a| a.ip().to_string()).unwrap_or_default(); checks.push(serde_json::json!({"name":"DNS 解析","ok":!v.is_empty(),"detail":format!("api.cloudflare.com → {ip}"),"ms":t0.elapsed().as_millis() as u64})); }
        _ => checks.push(serde_json::json!({"name":"DNS 解析","ok":false,"detail":"无法解析 api.cloudflare.com","ms":t0.elapsed().as_millis() as u64})),
    }
    // HTTPS 443
    let t0 = Instant::now();
    match tokio::time::timeout(Duration::from_secs(4), TcpStream::connect("region1.v2.argotunnel.com:443")).await {
        Ok(Ok(_)) => checks.push(serde_json::json!({"name":"HTTPS 443","ok":true,"detail":format!("region1.v2.argotunnel.com · {} ms", t0.elapsed().as_millis()),"ms":t0.elapsed().as_millis() as u64})),
        _ => checks.push(serde_json::json!({"name":"HTTPS 443","ok":false,"detail":"region1.v2.argotunnel.com 不可达","ms":t0.elapsed().as_millis() as u64})),
    }
    // UDP 53
    let t0 = Instant::now();
    let udp_ok = async {
        let sock = tokio::net::UdpSocket::bind("0.0.0.0:0").await.ok()?;
        sock.connect("1.1.1.1:53").await.ok()?;
        // minimal DNS query for example.com A
        let q: [u8; 29] = [0x12,0x34,0x01,0x00,0x00,0x01,0x00,0x00,0x00,0x00,0x00,0x00,0x07,b'e',b'x',b'a',b'm',b'p',b'l',b'e',0x03,b'c',b'o',b'm',0x00,0x00,0x01,0x00,0x01];
        sock.send(&q).await.ok()?;
        let mut buf = [0u8; 512];
        tokio::time::timeout(Duration::from_secs(3), sock.recv(&mut buf)).await.ok()?.ok()?;
        Some(())
    }.await;
    checks.push(serde_json::json!({"name":"UDP 53","ok":udp_ok.is_some(),"detail":if udp_ok.is_some() { format!("1.1.1.1 · {} ms", t0.elapsed().as_millis()) } else { "1.1.1.1 无响应".into() },"ms":t0.elapsed().as_millis() as u64}));
    // QUIC UDP 7844 (send probe; connectivity is considered ok when the datagram can be sent)
    let t0 = Instant::now();
    let quic_ok = async {
        let sock = tokio::net::UdpSocket::bind("0.0.0.0:0").await.ok()?;
        sock.connect("198.41.192.77:7844").await.ok()?;
        sock.send(&[0u8; 32]).await.ok()?;
        Some(())
    }.await;
    checks.push(serde_json::json!({"name":"QUIC (UDP 7844)","ok":quic_ok.is_some(),"detail":if quic_ok.is_some() { format!("198.41.192.77 · {} ms", t0.elapsed().as_millis()) } else { "UDP 7844 不可用".into() },"ms":t0.elapsed().as_millis() as u64}));
    serde_json::Value::Array(checks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Tunnel;

    #[test]
    fn host_port_parses_schemes_defaults_and_ipv6() {
        assert_eq!(host_port("http://127.0.0.1:8080"), Some(("127.0.0.1".into(), 8080)));
        assert_eq!(host_port("http://127.0.0.1:8080/path?q=1"), Some(("127.0.0.1".into(), 8080)));
        assert_eq!(host_port("https://example.com"), Some(("example.com".into(), 443)));
        assert_eq!(host_port("http://example.com"), Some(("example.com".into(), 80)));
        assert_eq!(host_port("ws://example.com/ws"), Some(("example.com".into(), 80)));
        assert_eq!(host_port("wss://example.com/ws"), Some(("example.com".into(), 443)));
        assert_eq!(host_port("tcp://10.0.0.2:22"), Some(("10.0.0.2".into(), 22)));
        assert_eq!(host_port("http://[::1]:9000/x"), Some(("::1".into(), 9000)));
        assert_eq!(host_port("http://user:pass@example.com:8081"), Some(("example.com".into(), 8081)));
        assert_eq!(host_port("http_status:404"), None);
        assert_eq!(host_port("unix:/tmp/app.sock"), None);
        assert_eq!(host_port("tcp://host"), None);
        assert_eq!(host_port("ftp://host:21"), None);
    }

    #[test]
    fn target_of_only_applies_to_local_tunnels_with_tunnel_id() {
        let d = std::env::temp_dir().join(format!("fncfd-dns-{}-{}", std::process::id(), crate::paths::now_ms()));
        let st = AppState::new(crate::paths::Paths::rooted(&d.to_string_lossy()));
        {
            let mut cfg = st.cfg.lock().unwrap();
            cfg.tunnels.push(Tunnel { id: "t_a".into(), kind: "local".into(), tunnel_id: "ABC-DEF".into(), ..Tunnel::default() });
            cfg.tunnels.push(Tunnel { id: "t_b".into(), kind: "local".into(), ..Tunnel::default() });
            cfg.tunnels.push(Tunnel { id: "t_c".into(), kind: "quick".into(), tunnel_id: "ABC".into(), ..Tunnel::default() });
        }
        assert_eq!(target_of(&st, "t_a").as_deref(), Some("abc-def.cfargotunnel.com"));
        assert_eq!(target_of(&st, "t_b"), None);
        assert_eq!(target_of(&st, "t_c"), None);
        assert_eq!(target_of(&st, "missing"), None);
        std::fs::remove_dir_all(&d).ok();
    }
    #[test]
    fn route_dns_overwrites_existing_records() {
        let a = route_dns_args("my-tunnel", "nas.example.com");
        assert_eq!(a[0..3], ["tunnel", "route", "dns"]);
        assert!(a.iter().any(|x| x == "--overwrite-dns"), "must overwrite existing A/AAAA/CNAME records: {a:?}");
        assert!(a.ends_with(&["my-tunnel".to_string(), "nas.example.com".to_string()]));
    }

}
