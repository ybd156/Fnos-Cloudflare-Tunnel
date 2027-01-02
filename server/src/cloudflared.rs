//! cloudflared binary discovery, argument construction and config.yml rendering.
use crate::config::{Settings, Tunnel};
use crate::paths::Paths;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct BinaryInfo {
    pub path: String,
    pub version: String,
    pub builtin_version: String,
    pub updated: bool,
    pub exists: bool,
    /// Version of a data-directory copy that exists but is not in use
    /// (typically older than the bundled binary). Empty when there is none.
    pub stale_version: String,
}

pub fn arch_slug() -> &'static str {
    match std::env::consts::ARCH { "aarch64" => "arm64", "arm" => "arm", "x86_64" => "amd64", other => other }
}

pub async fn version_of(bin: &Path) -> Option<String> {
    if !bin.exists() { return None; }
    let out = tokio::time::timeout(Duration::from_secs(5), tokio::process::Command::new(bin).arg("--version").output()).await.ok()?.ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().next().unwrap_or("").trim().to_string();
    if line.is_empty() { return None; }
    // "cloudflared version 2026.12.2 (built ...)" -> 2026.12.2
    let re = regex::Regex::new(r"version\s+([0-9][0-9A-Za-z.\-+]*)").ok()?;
    Some(re.captures(&line).map(|c| c[1].to_string()).unwrap_or_else(|| line.clone()))
}

/// Synchronous variant used while choosing between the bundled binary and a
/// data-directory copy. The cache in `Paths` keeps this to one call per binary.
pub fn version_of_sync(bin: &Path) -> Option<String> {
    if !bin.is_file() { return None; }
    let out = std::process::Command::new(bin).arg("--version").output().ok()?;
    if !out.status.success() { return None; }
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().next().unwrap_or("").trim().to_string();
    if line.is_empty() { return None; }
    let re = regex::Regex::new(r"version\s+([0-9][0-9A-Za-z.\-+]*)").ok()?;
    Some(re.captures(&line).map(|c| c[1].to_string()).unwrap_or_else(|| line.clone()))
}

/// Numeric dotted-version comparison (`2026.12.2` > `2026.10.5`).
pub fn version_gt(a: &str, b: &str) -> bool {
    let parse = |v: &str| -> Vec<u64> {
        v.split('.').map(|s| s.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0)).collect()
    };
    let (pa, pb) = (parse(a), parse(b));
    for i in 0..pa.len().max(pb.len()) {
        let x = *pa.get(i).unwrap_or(&0);
        let y = *pb.get(i).unwrap_or(&0);
        if x != y { return x > y; }
    }
    false
}

pub async fn binary_info(p: &Paths) -> BinaryInfo {
    let active = p.active_cf_bin();
    let updated = active == p.cf_bin_updated && p.cf_bin_updated.exists();
    let exists = active.exists();
    let version = version_of(&active).await.unwrap_or_default();
    let builtin_version = version_of(&p.cf_bin).await.unwrap_or_default();
    let stale_version = if !updated && p.cf_bin_updated.is_file() {
        version_of(&p.cf_bin_updated).await.unwrap_or_else(|| "未知版本".into())
    } else { String::new() };
    BinaryInfo { path: active.to_string_lossy().to_string(), version, builtin_version, updated, exists, stale_version }
}

/// Global flags shared by every invocation.
pub fn global_args(s: &Settings) -> Vec<String> {
    let mut a: Vec<String> = Vec::new();
    match s.protocol.as_str() { "http2" | "quic" => { a.push("--protocol".into()); a.push(s.protocol.clone()); } _ => {} }
    if !s.edge_ip_version.is_empty() { a.push("--edge-ip-version".into()); a.push(s.edge_ip_version.clone()); }
    if !s.region.is_empty() { a.push("--region".into()); a.push(s.region.clone()); }
    if s.metrics_port > 0 { a.push("--metrics".into()); a.push(format!("127.0.0.1:{}", s.metrics_port)); }
    if !s.log_level.is_empty() { a.push("--loglevel".into()); a.push(s.log_level.clone()); }
    a
}

pub fn split_extra(extra: &str) -> Vec<String> {
    // Simple shell-like splitter supporting single/double quotes.
    let mut out = Vec::new(); let mut cur = String::new(); let mut quote: Option<char> = None;
    for ch in extra.chars() {
        match quote {
            Some(q) if ch == q => quote = None,
            Some(_) => cur.push(ch),
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None if ch.is_whitespace() => { if !cur.is_empty() { out.push(std::mem::take(&mut cur)); } }
            None => cur.push(ch),
        }
    }
    if !cur.is_empty() { out.push(cur); }
    out
}

pub fn yaml_scalar(s: &str) -> String {
    if !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_./:*?".contains(c)) && !s.starts_with('*') { s.to_string() }
    else { format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"")) }
}

pub fn render_config_yml(p: &Paths, t: &Tunnel, s: &Settings) -> String {
    let mut out = String::new();
    let tunnel_ref = if !t.tunnel_id.is_empty() { t.tunnel_id.clone() } else if !t.tunnel_name.is_empty() { t.tunnel_name.clone() } else { t.id.clone() };
    out.push_str(&format!("tunnel: {}\n", yaml_scalar(&tunnel_ref)));
    let cred = if !t.credentials_file.is_empty() { PathBuf::from(&t.credentials_file) } else if !t.tunnel_id.is_empty() { p.credential_file(&t.tunnel_id) } else { PathBuf::new() };
    if !cred.as_os_str().is_empty() { out.push_str(&format!("credentials-file: {}\n", yaml_scalar(&cred.to_string_lossy()))); }
    if !s.protocol.is_empty() && s.protocol != "auto" { out.push_str(&format!("protocol: {}\n", s.protocol)); }
    if !s.edge_ip_version.is_empty() { out.push_str(&format!("edge-ip-version: {}\n", s.edge_ip_version)); }
    if !s.region.is_empty() { out.push_str(&format!("region: {}\n", s.region)); }
    out.push_str(&format!("loglevel: {}\n", if s.log_level.is_empty() { "info" } else { &s.log_level }));
    if s.metrics_port > 0 { out.push_str(&format!("metrics: 127.0.0.1:{}\n", s.metrics_port)); }
    out.push_str("no-autoupdate: true\n");
    out.push_str("ingress:\n");
    for r in t.effective_ingress() {
        if r.hostname.is_empty() {
            out.push_str(&format!("  - service: {}\n", yaml_scalar(&r.service)));
        } else {
            out.push_str(&format!("  - hostname: {}\n", yaml_scalar(&r.hostname)));
            if !r.path.is_empty() { out.push_str(&format!("    path: {}\n", yaml_scalar(&r.path))); }
            out.push_str(&format!("    service: {}\n", yaml_scalar(&r.service)));
            let mut origin: Vec<String> = Vec::new();
            if r.no_tls_verify { origin.push("      noTLSVerify: true".into()); }
            if !r.origin_server_name.is_empty() { origin.push(format!("      originServerName: {}", yaml_scalar(&r.origin_server_name))); }
            if !r.http_host_header.is_empty() { origin.push(format!("      httpHostHeader: {}", yaml_scalar(&r.http_host_header))); }
            if !origin.is_empty() { out.push_str("    originRequest:\n"); for l in origin { out.push_str(&l); out.push('\n'); } }
        }
    }
    out
}

/// Full argv (without argv[0]) for running a tunnel in the foreground.
pub fn run_args(p: &Paths, t: &Tunnel, s: &Settings) -> Vec<String> {
    let mut a: Vec<String> = vec!["tunnel".into(), "--no-autoupdate".into()];
    a.extend(global_args(s));
    match t.kind.as_str() {
        "token" => {
            // The token is handed to cloudflared through TUNNEL_TOKEN (see
            // supervisor::run_tunnel), never through argv where /proc exposes it.
            a.push("run".into());
        }
        "quick" => {
            a.push("--url".into()); a.push(t.target.clone());
        }
        "local" => {
            a.push("--config".into()); a.push(p.tunnel_config(&t.id).to_string_lossy().to_string());
            a.push("run".into());
            let name = if !t.tunnel_name.is_empty() { t.tunnel_name.clone() } else { t.id.clone() };
            a.push(name);
        }
        "config" => {
            let cfg = if !t.config_file.is_empty() { t.config_file.clone() } else { p.tunnel_config(&t.id).to_string_lossy().to_string() };
            a.push("--config".into()); a.push(cfg);
            a.push("run".into());
        }
        _ => { a.push("run".into()); }
    }
    if !t.extra_args.is_empty() { a.extend(split_extra(&t.extra_args)); }
    a
}

pub fn base_command(p: &Paths, bin: &Path) -> tokio::process::Command {
    let mut c = tokio::process::Command::new(bin);
    c.env("HOME", &p.pkg_var).env("CLOUDFLARED_HOME", &p.cf_dir).env("NO_COLOR", "1");
    c.kill_on_drop(true);
    c
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct RunResult { pub ok: bool, pub code: i32, pub stdout: String, pub stderr: String }

pub async fn run_quick(p: &Paths, bin: &Path, args: &[String], timeout_secs: u64) -> Result<RunResult, String> {
    if !bin.exists() { return Err("未找到 cloudflared 可执行文件".into()); }
    let mut c = base_command(p, bin);
    c.args(args).stdin(std::process::Stdio::null());
    let out = tokio::time::timeout(Duration::from_secs(timeout_secs), c.output()).await
        .map_err(|_| format!("cloudflared 执行超时（{timeout_secs}s）"))?.map_err(|e| format!("无法执行 cloudflared：{e}"))?;
    let code = out.status.code().unwrap_or(-1);
    Ok(RunResult { ok: out.status.success(), code, stdout: String::from_utf8_lossy(&out.stdout).to_string(), stderr: String::from_utf8_lossy(&out.stderr).to_string() })
}

pub fn decode_token(token: &str) -> Option<(String, String)> {
    // Token is base64(JSON{ a: account, t: tunnel id, s: secret })
    let raw = base64_decode(token)?;
    let v: serde_json::Value = serde_json::from_slice(&raw).ok()?;
    Some((v.get("a")?.as_str()?.to_string(), v.get("t")?.as_str()?.to_string()))
}

fn base64_decode(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new(); let mut buf: u32 = 0; let mut bits = 0;
    for b in s.bytes() {
        if b == b'=' || b.is_ascii_whitespace() { continue; }
        let v = match b { b'A'..=b'Z' => b - b'A', b'a'..=b'z' => b - b'a' + 26, b'0'..=b'9' => b - b'0' + 52, b'+' | b'-' => 62, b'/' | b'_' => 63, _ => return None } as u32;
        buf = (buf << 6) | v; bits += 6;
        if bits >= 8 { bits -= 8; out.push(((buf >> bits) & 0xff) as u8); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Ingress;

    fn paths() -> Paths { Paths::rooted("/tmp/fncfd-cf-test") }

    #[test]
    fn split_extra_handles_quotes_and_whitespace() {
        assert_eq!(split_extra("--foo \"bar baz\" 'qux'"), vec!["--foo", "bar baz", "qux"]);
        assert_eq!(split_extra("  --a=1   --b  "), vec!["--a=1", "--b"]);
        assert!(split_extra("").is_empty());
        assert_eq!(split_extra("--x 'unterminated"), vec!["--x", "unterminated"]);
    }

    #[test]
    fn yaml_scalar_quotes_only_when_needed() {
        assert_eq!(yaml_scalar("app.example.com"), "app.example.com");
        assert_eq!(yaml_scalar("http://127.0.0.1:8080"), "http://127.0.0.1:8080");
        assert_eq!(yaml_scalar(""), "\"\"");
        assert_eq!(yaml_scalar("hello world"), "\"hello world\"");
        assert_eq!(yaml_scalar("*wildcard"), "\"*wildcard\"");
        assert_eq!(yaml_scalar("a\"b\\c"), "\"a\\\"b\\\\c\"");
    }

    #[test]
    fn render_config_yml_includes_global_and_origin_options() {
        let p = paths();
        let t = Tunnel {
            id: "t_1".into(), kind: "local".into(), tunnel_id: "11111111-2222-3333-4444-555555555555".into(),
            catch_all: "http_status:503".into(),
            ingress: vec![
                Ingress { hostname: "app.example.com".into(), path: "/api".into(), service: "http://127.0.0.1:8080".into(), no_tls_verify: true, origin_server_name: "origin.local".into(), http_host_header: "host.local".into() },
                Ingress { hostname: "ssh.example.com".into(), service: "tcp://127.0.0.1:22".into(), ..Default::default() },
            ],
            ..Tunnel::default()
        };
        let s = Settings { protocol: "quic".into(), edge_ip_version: "4".into(), region: "hkg".into(), log_level: "debug".into(), metrics_port: 20241, ..Settings::default() };
        let y = render_config_yml(&p, &t, &s);
        assert!(y.contains("tunnel: 11111111-2222-3333-4444-555555555555\n"));
        assert!(y.contains("credentials-file: /tmp/fncfd-cf-test/var/.cloudflared/11111111-2222-3333-4444-555555555555.json\n"));
        assert!(y.contains("protocol: quic\n"));
        assert!(y.contains("edge-ip-version: 4\n"));
        assert!(y.contains("region: hkg\n"));
        assert!(y.contains("loglevel: debug\n"));
        assert!(y.contains("metrics: 127.0.0.1:20241\n"));
        assert!(y.contains("no-autoupdate: true\n"));
        assert!(y.contains("  - hostname: app.example.com\n    path: /api\n    service: http://127.0.0.1:8080\n    originRequest:\n"));
        assert!(y.contains("      noTLSVerify: true\n      originServerName: origin.local\n      httpHostHeader: host.local\n"));
        assert!(y.contains("  - service: http_status:503\n"));
        assert!(y.trim_end().ends_with("- service: http_status:503"));
    }

    #[test]
    fn render_config_yml_uses_name_or_id_for_tunnel_ref() {
        let p = paths();
        let s = Settings::default();
        let by_name = Tunnel { id: "t_x".into(), kind: "local".into(), tunnel_name: "home-tunnel".into(), ..Tunnel::default() };
        let y = render_config_yml(&p, &by_name, &s);
        assert!(y.starts_with("tunnel: home-tunnel\n"));
        assert!(!y.contains("credentials-file:"));
        let by_id = Tunnel { id: "t_x".into(), kind: "local".into(), ..Tunnel::default() };
        assert!(render_config_yml(&p, &by_id, &s).starts_with("tunnel: t_x\n"));
    }

    #[test]
    fn run_args_for_each_tunnel_kind() {
        let p = paths();
        let s = Settings::default();
        let token = Tunnel { kind: "token".into(), token: "tok".into(), extra_args: "--grace-period 5s".into(), ..Tunnel::default() };
        let a = run_args(&p, &token, &s);
        assert_eq!(a, vec!["tunnel", "--no-autoupdate", "--loglevel", "info", "run", "--grace-period", "5s"]);
        assert!(!a.iter().any(|x| x.contains("tok")), "token must not be in argv");
        let quick = Tunnel { kind: "quick".into(), target: "http://localhost:8080".into(), ..Tunnel::default() };
        assert_eq!(run_args(&p, &quick, &s), vec!["tunnel", "--no-autoupdate", "--loglevel", "info", "--url", "http://localhost:8080"]);
        let local = Tunnel { id: "t_l".into(), kind: "local".into(), tunnel_name: "my-tunnel".into(), ..Tunnel::default() };
        let a = run_args(&p, &local, &s);
        assert_eq!(a[4..], ["--config", "/tmp/fncfd-cf-test/var/tunnels/t_l.yml", "run", "my-tunnel"]);
        let cfg = Tunnel { id: "t_c".into(), kind: "config".into(), config_file: "/etc/cloudflared/c.yml".into(), ..Tunnel::default() };
        let a = run_args(&p, &cfg, &s);
        assert_eq!(a[4..], ["--config", "/etc/cloudflared/c.yml", "run"]);
    }

    #[test]
    fn global_args_reflect_settings() {
        let s = Settings { protocol: "http2".into(), edge_ip_version: "6".into(), region: "sin".into(), log_level: "warn".into(), metrics_port: 9000, ..Settings::default() };
        assert_eq!(global_args(&s), vec!["--protocol", "http2", "--edge-ip-version", "6", "--region", "sin", "--metrics", "127.0.0.1:9000", "--loglevel", "warn"]);
        assert_eq!(global_args(&Settings::default()), vec!["--loglevel", "info"]);
    }

    #[test]
    fn decode_token_reads_account_and_tunnel_id() {
        let (a, t) = decode_token("eyJhIjoiYWNjIiwidCI6InRpZCIsInMiOiJzZWMifQ==").unwrap();
        assert_eq!((a.as_str(), t.as_str()), ("acc", "tid"));
        assert!(decode_token("not-base64!!").is_none());
        assert!(decode_token("aGVsbG8=").is_none());
    }

    #[tokio::test]
    async fn version_of_runs_binary_and_parses_version() {
        use std::os::unix::fs::PermissionsExt;
        let d = std::env::temp_dir().join(format!("fncfd-ver-{}-{}", std::process::id(), crate::paths::now_ms()));
        std::fs::create_dir_all(&d).unwrap();
        let bin = d.join("cloudflared");
        std::fs::write(&bin, "#!/bin/sh\necho 'cloudflared version 2026.12.2 (built 2026-12-01)'\n").unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(version_of(&bin).await.as_deref(), Some("2026.12.2"));
        assert_eq!(version_of(&d.join("missing")).await, None);
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn version_gt_compares_dotted_versions_numerically() {
        assert!(version_gt("2026.12.2", "2026.10.5"));
        assert!(version_gt("2027.1.0", "2026.12.2"));
        assert!(version_gt("2026.12.10", "2026.12.2"));
        assert!(!version_gt("2026.10.5", "2026.12.2"));
        assert!(!version_gt("2026.12.2", "2026.12.2"));
        assert!(!version_gt("2026.12", "2026.12.0"));
    }
}
