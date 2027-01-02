//! Tunnel and settings CRUD with validation; keeps config.json and runtime in sync.
use crate::config::{self, Config, Ingress, Settings, Tunnel};
use crate::state::AppState;
use serde_json::Value;
use std::sync::Arc;
use std::sync::OnceLock;

fn host_re() -> &'static regex::Regex {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"^(\*\.)?([a-zA-Z0-9]([a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?\.)+[a-zA-Z]{2,}$").unwrap())
}
fn uuid_re() -> &'static regex::Regex {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}").unwrap())
}

pub fn valid_hostname(h: &str) -> bool { host_re().is_match(h) }

fn bare_host_port(s: &str) -> bool {
    // hostname or bracketed IPv6, followed by :port and optional path
    regex::Regex::new(r"^(?:\[[0-9A-Fa-f:]+\]|[A-Za-z0-9.\-]+):\d{1,5}(/.*)?$").map(|r| r.is_match(s)).unwrap_or(false)
}

fn svc_ok(s: &str) -> bool {
    if s.is_empty() || s.len() > 300 || s.chars().any(|c| c.is_whitespace() || c.is_control()) { return false; }
    for p in ["http://", "https://", "tcp://", "ssh://", "rdp://", "smb://", "unix:", "http_status:", "hello-world", "bastion", "ws://", "wss://"] {
        if s.starts_with(p) { return true; }
    }
    // bare host:port is accepted and treated as http
    bare_host_port(s)
}

fn normalize_service(s: &str) -> String {
    let s = s.trim();
    if s.is_empty() { return String::new(); }
    if s.contains("://") || s.starts_with("unix:") || s.starts_with("http_status:") || s == "hello-world" || s == "bastion" { return s.to_string(); }
    if bare_host_port(s) { return format!("http://{s}"); }
    s.to_string()
}

fn s(v: &Value, k: &str) -> Option<String> { v.get(k).and_then(|x| x.as_str()).map(|x| x.to_string()) }
fn b(v: &Value, k: &str) -> Option<bool> { v.get(k).and_then(|x| x.as_bool()) }

fn apply_payload(t: &mut Tunnel, v: &Value, creating: bool) {
    if let Some(x) = s(v, "name") { t.name = x; }
    if let Some(x) = s(v, "type").or_else(|| s(v, "kind")) { t.kind = x; }
    if let Some(x) = b(v, "enabled") { t.enabled = x; }
    if let Some(x) = b(v, "autoStart") { t.auto_start = x; }
    if let Some(x) = b(v, "autoDns") { t.auto_dns = x; }
    if let Some(x) = s(v, "note") { t.note = x; }
    if let Some(x) = s(v, "target") { t.target = x; }
    if let Some(x) = s(v, "quickHostname") { t.quick_hostname = x; }
    if let Some(x) = s(v, "tunnelName") { t.tunnel_name = x; }
    if let Some(x) = s(v, "tunnelId") { t.tunnel_id = x; }
    if let Some(x) = s(v, "credentialsFile") { t.credentials_file = x; }
    if let Some(x) = s(v, "configFile") { t.config_file = x; }
    if let Some(x) = s(v, "catchAll") { t.catch_all = x; }
    if let Some(x) = s(v, "extraArgs") { t.extra_args = x; }
    if let Some(x) = s(v, "token") {
        // An empty or masked value on edit means "keep the stored token".
        if !(x.trim().is_empty() || x.contains('•') || x.contains('…')) { t.token = x; }
        else if creating { t.token = x; }
    }
    if let Some(arr) = v.get("ingress").and_then(|x| x.as_array()) {
        let mut rules = Vec::new();
        for r in arr {
            let hostname = s(r, "hostname").unwrap_or_default().trim().to_lowercase();
            let service = normalize_service(&s(r, "service").unwrap_or_default());
            if hostname.is_empty() && service.is_empty() { continue; }
            rules.push(Ingress {
                hostname, service,
                path: s(r, "path").unwrap_or_default().trim().to_string(),
                no_tls_verify: b(r, "noTLSVerify").unwrap_or(false),
                origin_server_name: s(r, "originServerName").unwrap_or_default().trim().to_string(),
                http_host_header: s(r, "httpHostHeader").unwrap_or_default().trim().to_string(),
            });
        }
        t.ingress = rules;
    }
}

fn validate(t: &Tunnel) -> Result<(), String> {
    if t.name.trim().is_empty() { return Err("请填写隧道名称".into()); }
    if t.name.chars().count() > 80 { return Err("隧道名称不能超过 80 个字符".into()); }
    match t.kind.as_str() {
        "token" => {
            if t.token.is_empty() { return Err("请填写 Token".into()); }
            if crate::cloudflared::decode_token(&t.token).is_none() { return Err("Token 格式无效：应为 Zero Trust 控制台生成的隧道 Token（Base64）".into()); }
        }
        "quick" => {
            if t.target.is_empty() { return Err("请填写本地服务地址".into()); }
            if !regex::Regex::new(r"^[a-zA-Z][a-zA-Z0-9+.\-]*://[^\s]+$").map(|r| r.is_match(&t.target)).unwrap_or(false) { return Err("本地服务地址格式无效，例如 http://localhost:8080".into()); }
        }
        "local" => {
            if t.tunnel_id.is_empty() && t.tunnel_name.is_empty() { return Err("请填写 Cloudflare 隧道名称".into()); }
            if !t.tunnel_id.is_empty() && !uuid_re().is_match(&t.tunnel_id) { return Err("隧道 ID 应为 UUID 格式".into()); }
            if !t.tunnel_name.is_empty() && !config::valid_tunnel_name(&t.tunnel_name) { return Err("隧道名称只能包含字母、数字、点、下划线和短横线（最多 64 个字符）".into()); }
        }
        "config" => {
            if !t.config_file.is_empty() {
                let p = std::path::Path::new(&t.config_file);
                if !p.is_file() { return Err(format!("配置文件不存在：{}", t.config_file)); }
            } else if t.ingress.is_empty() { return Err("至少需要一条入站规则，或指定已有配置文件".into()); }
        }
        other => return Err(format!("不支持的隧道类型：{other}")),
    }
    let mut seen = std::collections::HashSet::new();
    for r in &t.ingress {
        if r.hostname.is_empty() && matches!(t.kind.as_str(), "local") { return Err("每条入站规则都需要填写主机名".into()); }
        if !r.hostname.is_empty() && !valid_hostname(&r.hostname) { return Err(format!("主机名格式无效：{}（示例：app.example.com）", r.hostname)); }
        if r.service.is_empty() { return Err(format!("请为 {} 填写服务地址", if r.hostname.is_empty() { "默认规则" } else { &r.hostname })); }
        if !svc_ok(&r.service) { return Err(format!("服务地址格式无效：{}（示例：http://127.0.0.1:8080）", r.service)); }
        if !r.hostname.is_empty() && !seen.insert(r.hostname.clone()) { return Err(format!("主机名重复：{}", r.hostname)); }
    }
    if t.kind == "local" || t.kind == "config" {
        if let Some(r) = t.ingress.iter().find(|r| r.hostname.is_empty()) {
            if t.ingress.iter().position(|x| x.hostname.is_empty()) != Some(t.ingress.len() - 1) { let _ = r; return Err("没有主机名的兜底规则只能放在最后一条".into()); }
        }
    }
    Ok(())
}

async fn materialize_local(st: &Arc<AppState>, t: &mut Tunnel) -> Result<(), String> {
    if !t.tunnel_id.is_empty() || t.tunnel_name.is_empty() { return Ok(()); }
    if t.kind != "local" { return Ok(()); }
    if !st.paths.cert_file.exists() { return Err("尚未登录 Cloudflare 账号，无法自动创建隧道。请先到「账号」页登录，或填写已有的隧道 ID。".into()); }
    let bin = st.paths.active_cf_bin();
    if !bin.exists() { return Err("未找到 cloudflared，无法创建隧道".into()); }
    let args = vec!["tunnel".to_string(), "create".into(), t.tunnel_name.clone()];
    let r = crate::cloudflared::run_quick(&st.paths, &bin, &args, 40).await?;
    let combined = format!("{}\n{}", r.stdout, r.stderr);
    if !r.ok { return Err(format!("创建云端隧道失败：{}", r.stderr.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("cloudflared 返回错误").trim())); }
    let id = uuid_re().find(&combined).map(|m| m.as_str().to_lowercase()).ok_or_else(|| "cloudflared 未返回隧道 ID".to_string())?;
    t.tunnel_id = id.clone();
    t.credentials_file = st.paths.credential_file(&id).to_string_lossy().to_string();
    st.app("INFO", &format!("已在 Cloudflare 创建隧道 {}（{}）", t.tunnel_name, id));
    Ok(())
}

pub async fn create(st: &Arc<AppState>, v: &Value) -> Result<Tunnel, String> {
    let mut t = Tunnel::default();
    apply_payload(&mut t, v, true);
    t.id = config::new_id();
    t.normalize();
    if t.kind == "local" && t.tunnel_id.is_empty() { materialize_local(st, &mut t).await?; }
    if t.kind == "token" { if let Some((_, tid)) = crate::cloudflared::decode_token(&t.token) { t.tunnel_id = tid; } }
    validate(&t)?;
    let saved = {
        let mut cfg = st.cfg.lock().unwrap();
        cfg.tunnels.push(t.clone());
        match st.save(&cfg) { Ok(_) => true, Err(e) => { cfg.tunnels.retain(|x| x.id != t.id); st.app("ERROR", &format!("保存配置失败：{e}")); return Err(format!("保存配置失败：{e}")); } }
    };
    let _ = saved;
    st.app("INFO", &format!("已创建隧道 {}（{} · {}）", t.name, t.id, t.kind));
    st.dirty("tunnels");
    if t.kind == "local" && t.auto_dns && !t.tunnel_id.is_empty() {
        let st2 = st.clone(); let id = t.id.clone();
        tokio::spawn(async move { crate::dns::ensure(&st2, &id).await; });
    }
    Ok(t)
}

pub async fn update(st: &Arc<AppState>, id: &str, v: &Value) -> Result<Tunnel, String> {
    let mut t = st.tunnel(id).ok_or_else(|| "隧道不存在".to_string())?;
    apply_payload(&mut t, v, false);
    t.normalize();
    if t.kind == "token" { if let Some((_, tid)) = crate::cloudflared::decode_token(&t.token) { t.tunnel_id = tid; } }
    validate(&t)?;
    {
        let mut cfg = st.cfg.lock().unwrap();
        let idx = cfg.tunnels.iter().position(|x| x.id == id).ok_or_else(|| "隧道不存在".to_string())?;
        let old = cfg.tunnels[idx].clone();
        cfg.tunnels[idx] = t.clone();
        if let Err(e) = st.save(&cfg) { cfg.tunnels[idx] = old; return Err(format!("保存配置失败：{e}")); }
    }
    st.app("INFO", &format!("已更新隧道 {} 的配置", t.name));
    st.dirty("tunnels");
    let status = st.rt(id).status;
    if matches!(status.as_str(), "running" | "starting") {
        let st2 = st.clone(); let id2 = id.to_string();
        tokio::spawn(async move { let _ = crate::supervisor::restart(&st2, &id2).await; });
    }
    Ok(t)
}

pub async fn remove(st: &Arc<AppState>, id: &str) -> Result<(), String> {
    if st.tunnel(id).is_none() { return Err("隧道不存在".into()); }
    let _ = crate::supervisor::stop_and_wait(st, id, 5000).await;
    {
        let mut cfg = st.cfg.lock().unwrap();
        let before = cfg.tunnels.clone();
        cfg.tunnels.retain(|t| t.id != id);
        if let Err(e) = st.save(&cfg) { cfg.tunnels = before; return Err(format!("保存配置失败：{e}")); }
    }
    st.runtimes.lock().unwrap().remove(id);
    st.rings.lock().unwrap().remove(id);
    crate::paths::unlink_quiet(&st.paths.tunnel_log(id));
    if config::safe_id(id) {
        let dir = st.paths.tunnels_dir.join(id);
        if dir.starts_with(&st.paths.tunnels_dir) { let _ = std::fs::remove_dir_all(&dir); }
    }
    st.app("INFO", &format!("已删除隧道 {id}（云端隧道与 DNS 记录不受影响）"));
    st.dirty("tunnels");
    Ok(())
}

pub fn update_settings(st: &Arc<AppState>, v: &Value) -> Result<Settings, String> {
    let mut cur = st.settings();
    if let Some(x) = s(v, "protocol") { if !matches!(x.as_str(), "auto" | "http2" | "quic") { return Err("协议只能是 auto、http2 或 quic".into()); } cur.protocol = x; }
    if let Some(x) = s(v, "edgeIpVersion") { if !matches!(x.as_str(), "" | "4" | "6") { return Err("边缘 IP 版本只能是自动、IPv4 或 IPv6".into()); } cur.edge_ip_version = x; }
    if let Some(x) = s(v, "region") { if x.chars().count() > 64 || x.chars().any(|c| c.is_whitespace() || c.is_control()) { return Err("区域代码格式无效".into()); } cur.region = x.trim().to_string(); }
    if let Some(x) = s(v, "logLevel") { if !matches!(x.as_str(), "debug" | "info" | "warn" | "error") { return Err("日志级别只能是 debug、info、warn 或 error".into()); } cur.log_level = x; }
    if let Some(x) = s(v, "extraArgs") { if x.chars().count() > 512 { return Err("附加参数不能超过 512 个字符".into()); } if x.chars().any(|c| c.is_control()) { return Err("附加参数包含非法字符".into()); } cur.extra_args = x.trim().to_string(); }
    if let Some(x) = v.get("metricsPort") {
        let port = if let Some(n) = x.as_i64() { n } else if let Some(txt) = x.as_str() { txt.trim().parse::<i64>().map_err(|_| "指标端口需为数字".to_string())? } else { return Err("指标端口需为数字".into()); };
        if !(0..=65535).contains(&port) { return Err("指标端口需在 0–65535 之间".into()); }
        cur.metrics_port = port;
    }
    if let Some(x) = b(v, "autoStart") { cur.auto_start = x; }
    if let Some(x) = b(v, "autoRestart") { cur.auto_restart = x; }
    cur.normalize();
    {
        let mut cfg = st.cfg.lock().unwrap();
        let old = cfg.settings.clone();
        cfg.settings = cur.clone();
        if let Err(e) = st.save(&cfg) { cfg.settings = old; return Err(format!("保存配置失败：{e}")); }
    }
    st.app("INFO", "全局设置已保存");
    st.dirty("settings");
    Ok(cur)
}

pub fn config_preview(st: &AppState, id: &str) -> Result<String, String> {
    let t = st.tunnel(id).ok_or_else(|| "隧道不存在".to_string())?;
    let s = st.settings();
    match t.kind.as_str() {
        "local" | "config" => Ok(crate::cloudflared::render_config_yml(&st.paths, &t, &s)),
        "quick" => Ok(format!("# 快速隧道由命令行参数托管\n# target: {}\n", t.target)),
        "token" => Ok("# Token 隧道：路由由 Cloudflare Zero Trust 控制台下发\n# 本机不生成 config.yml\n".to_string()),
        _ => Ok(String::new()),
    }
}

pub fn _unused(_: &Config) {}

#[cfg(test)]
mod tests {
    use super::*;

    fn local_with(rules: Vec<Ingress>) -> Tunnel {
        Tunnel { id: "t_test".into(), name: "test".into(), kind: "local".into(), tunnel_id: "11111111-2222-3333-4444-555555555555".into(), ingress: rules, ..Tunnel::default() }
    }

    #[test]
    fn hostname_and_service_validation() {
        assert!(valid_hostname("app.example.com"));
        assert!(valid_hostname("*.example.com"));
        assert!(!valid_hostname("localhost"));
        assert!(!valid_hostname("-bad.example.com"));
        assert!(!valid_hostname("app..example.com"));
        assert_eq!(normalize_service("127.0.0.1:8080"), "http://127.0.0.1:8080");
        assert_eq!(normalize_service("[::1]:9000/x"), "http://[::1]:9000/x");
        assert_eq!(normalize_service("https://example.com"), "https://example.com");
        assert_eq!(normalize_service("unix:/tmp/app.sock"), "unix:/tmp/app.sock");
        assert_eq!(normalize_service("hello-world"), "hello-world");
        assert!(svc_ok("http://127.0.0.1:8080"));
        assert!(svc_ok("tcp://127.0.0.1:22"));
        assert!(svc_ok("http_status:404"));
        assert!(!svc_ok("javascript:alert(1)"));
        assert!(!svc_ok("http://bad space"));
        assert!(!svc_ok(""));
    }

    #[test]
    fn validate_accepts_valid_local_tunnel() {
        let t = local_with(vec![
            Ingress { hostname: "app.example.com".into(), service: "http://127.0.0.1:8080".into(), ..Default::default() },
            Ingress { hostname: "ssh.example.com".into(), service: "tcp://127.0.0.1:22".into(), ..Default::default() },
        ]);
        assert!(validate(&t).is_ok());
    }

    #[test]
    fn validate_rejects_bad_tokens_targets_and_ingress() {
        let mut tok = Tunnel { name: "tok".into(), kind: "token".into(), token: "bad".into(), ..Tunnel::default() };
        assert!(validate(&tok).unwrap_err().contains("Token 格式无效"));
        tok.token = "eyJhIjoiYWNjIiwidCI6InRpZCIsInMiOiJzZWMifQ==".into();
        assert!(validate(&tok).is_ok());

        let quick = Tunnel { name: "q".into(), kind: "quick".into(), target: "localhost:8080".into(), ..Tunnel::default() };
        assert!(validate(&quick).unwrap_err().contains("本地服务地址格式无效"));

        let single = local_with(vec![Ingress { hostname: "app.example.com".into(), service: "http://127.0.0.1:8080".into(), ..Default::default() }]);
        assert!(validate(&single).is_ok());

        let dup = local_with(vec![
            Ingress { hostname: "app.example.com".into(), service: "http://127.0.0.1:8080".into(), ..Default::default() },
            Ingress { hostname: "app.example.com".into(), service: "http://127.0.0.1:8081".into(), ..Default::default() },
        ]);
        assert!(validate(&dup).unwrap_err().contains("主机名重复"));

        let early_catchall = Tunnel { id: "t_cfg".into(), name: "cfg".into(), kind: "config".into(), ingress: vec![
            Ingress { service: "http_status:404".into(), ..Default::default() },
            Ingress { hostname: "app.example.com".into(), service: "http://127.0.0.1:8080".into(), ..Default::default() },
        ], ..Tunnel::default() };
        assert!(validate(&early_catchall).unwrap_err().contains("兜底规则只能放在最后"));

        let bad_host = local_with(vec![Ingress { hostname: "not a host".into(), service: "http://127.0.0.1:8080".into(), ..Default::default() }]);
        assert!(validate(&bad_host).unwrap_err().contains("主机名格式无效"));

        let cfg = Tunnel { kind: "config".into(), name: "cfg".into(), config_file: "/definitely/not/here.yml".into(), ..Tunnel::default() };
        assert!(validate(&cfg).unwrap_err().contains("配置文件不存在"));
        let cfg_no_rules = Tunnel { kind: "config".into(), name: "cfg".into(), ..Tunnel::default() };
        assert!(validate(&cfg_no_rules).unwrap_err().contains("至少需要一条入站规则"));
    }

    #[test]
    fn apply_payload_keeps_masked_token_and_normalizes_ingress() {
        let mut t = Tunnel { kind: "token".into(), token: "eyJhIjoiYWNjIiwidCI6InRpZCIsInMiOiJzZWMifQ==".into(), ..Tunnel::default() };
        let v = serde_json::json!({"name":" new name ","token":"eyJh…zZWMifQ","ingress":[{"hostname":" App.Example.com ","service":"127.0.0.1:8080"},{"hostname":"","service":""}]});
        apply_payload(&mut t, &v, false);
        assert_eq!(t.name, " new name ");
        assert!(t.token.starts_with("eyJhIjoi"));
        assert_eq!(t.ingress.len(), 1);
        assert_eq!(t.ingress[0].hostname, "app.example.com");
        assert_eq!(t.ingress[0].service, "http://127.0.0.1:8080");
        apply_payload(&mut t, &serde_json::json!({"token":"newtoken"}), false);
        assert_eq!(t.token, "newtoken");
    }
}
