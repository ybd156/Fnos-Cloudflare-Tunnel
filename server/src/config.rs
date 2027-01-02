//! Persisted configuration (config.json) — the on-disk schema is shared with
//! the previous Go implementation and must stay compatible.
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub protocol: String,
    #[serde(rename = "edgeIpVersion")]
    pub edge_ip_version: String,
    pub region: String,
    #[serde(rename = "logLevel")]
    pub log_level: String,
    #[serde(rename = "metricsPort")]
    pub metrics_port: i64,
    #[serde(rename = "extraArgs")]
    pub extra_args: String,
    #[serde(rename = "autoStart")]
    pub auto_start: bool,
    #[serde(rename = "autoRestart")]
    pub auto_restart: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Settings { protocol: "auto".into(), edge_ip_version: String::new(), region: String::new(), log_level: "info".into(), metrics_port: 0, extra_args: String::new(), auto_start: true, auto_restart: true }
    }
}
impl Settings {
    pub fn normalize(&mut self) {
        if !matches!(self.protocol.as_str(), "auto" | "http2" | "quic") { self.protocol = "auto".into(); }
        if !matches!(self.edge_ip_version.as_str(), "" | "4" | "6") { self.edge_ip_version.clear(); }
        if !matches!(self.log_level.as_str(), "debug" | "info" | "warn" | "error") { self.log_level = "info".into(); }
        if self.metrics_port < 0 || self.metrics_port > 65535 { self.metrics_port = 0; }
        self.region = self.region.trim().chars().take(64).collect();
        self.extra_args = self.extra_args.trim().chars().take(512).collect();
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Ingress {
    pub hostname: String,
    pub path: String,
    pub service: String,
    #[serde(rename = "noTLSVerify")]
    pub no_tls_verify: bool,
    #[serde(rename = "originServerName")]
    pub origin_server_name: String,
    #[serde(rename = "httpHostHeader")]
    pub http_host_header: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Tunnel {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub enabled: bool,
    #[serde(rename = "autoStart")]
    pub auto_start: bool,
    #[serde(rename = "autoDns")]
    pub auto_dns: bool,
    pub token: String,
    pub target: String,
    #[serde(rename = "quickHostname")]
    pub quick_hostname: String,
    #[serde(rename = "tunnelName")]
    pub tunnel_name: String,
    #[serde(rename = "tunnelId")]
    pub tunnel_id: String,
    #[serde(rename = "credentialsFile")]
    pub credentials_file: String,
    #[serde(rename = "configFile")]
    pub config_file: String,
    pub ingress: Vec<Ingress>,
    #[serde(rename = "catchAll")]
    pub catch_all: String,
    #[serde(rename = "extraArgs")]
    pub extra_args: String,
    pub note: String,
}
impl Default for Tunnel {
    fn default() -> Self {
        Tunnel { id: String::new(), name: String::new(), kind: "token".into(), enabled: true, auto_start: true, auto_dns: true, token: String::new(), target: String::new(), quick_hostname: String::new(), tunnel_name: String::new(), tunnel_id: String::new(), credentials_file: String::new(), config_file: String::new(), ingress: Vec::new(), catch_all: "http_status:404".into(), extra_args: String::new(), note: String::new() }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Config {
    pub version: i64,
    pub settings: Settings,
    pub tunnels: Vec<Tunnel>,
}
impl Default for Config {
    fn default() -> Self { Config { version: 1, settings: Settings::default(), tunnels: Vec::new() } }
}

pub fn safe_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}
pub fn new_id() -> String { format!("t_{}", crate::paths::random_hex(6)) }
pub fn valid_tunnel_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64 && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_' || b == b'-')
}
pub fn mask_secret(secret: &str) -> String {
    if secret.is_empty() { return String::new(); }
    let r: Vec<char> = secret.chars().collect();
    if r.len() <= 12 { return "••••••••".into(); }
    let head: String = r[..6].iter().collect();
    let tail: String = r[r.len() - 4..].iter().collect();
    format!("{head}…{tail}")
}

impl Tunnel {
    pub fn normalize(&mut self) {
        if !safe_id(&self.id) { self.id = new_id(); }
        if !matches!(self.kind.as_str(), "token" | "quick" | "local" | "config") { self.kind = "token".into(); }
        self.name = self.name.trim().chars().take(80).collect();
        if self.name.is_empty() { self.name = "tunnel".into(); }
        if self.catch_all.trim().is_empty() { self.catch_all = "http_status:404".into(); }
        self.token = self.token.trim().to_string();
        self.target = self.target.trim().to_string();
        self.tunnel_name = self.tunnel_name.trim().to_string();
        self.tunnel_id = self.tunnel_id.trim().to_lowercase();
        self.note = self.note.trim().chars().take(200).collect();
        self.extra_args = self.extra_args.trim().chars().take(512).collect();
        for r in &mut self.ingress {
            r.hostname = r.hostname.trim().to_lowercase();
            r.service = r.service.trim().to_string();
            r.path = r.path.trim().to_string();
        }
        self.ingress.retain(|r| !r.hostname.is_empty() || !r.service.is_empty());
    }
    /// cloudflared needs at least one ingress rule; an empty list is fine for
    /// token/quick tunnels where routing comes from the cloud.
    pub fn effective_ingress(&self) -> Vec<Ingress> {
        if matches!(self.kind.as_str(), "local" | "config") {
            if self.ingress.is_empty() { return vec![Ingress { service: "http_status:404".into(), ..Default::default() }]; }
            let mut v = self.ingress.clone();
            let last = v.last().unwrap();
            if !last.hostname.is_empty() { v.push(Ingress { service: self.catch_all.clone(), ..Default::default() }); }
            v
        } else { Vec::new() }
    }
}

pub fn load(path: &Path) -> (Config, Option<String>) {
    let raw = match std::fs::read(path) { Ok(r) => r, Err(_) => return (Config::default(), None) };
    match serde_json::from_slice::<Config>(&raw) {
        Ok(mut c) => { c.settings.normalize(); for t in &mut c.tunnels { t.normalize(); } (c, None) }
        Err(e) => {
            // Keep the unreadable file for the operator instead of overwriting it.
            let bak = path.with_extension(format!("json.corrupt-{}", crate::paths::now_ms()));
            let _ = std::fs::rename(path, &bak);
            (Config::default(), Some(format!("config.json 无法解析（{e}），已另存为 {} 并重置为默认配置", bak.display())))
        }
    }
}

pub fn save(path: &Path, cfg: &Config) -> std::io::Result<()> {
    let mut data = serde_json::to_vec_pretty(cfg).map_err(std::io::Error::other)?;
    data.push(b'\n');
    crate::paths::atomic_write(path, &data, 0o600)
}

/// Merge wizard_* environment variables into config.json without touching
/// tunnels, tokens or unknown top-level keys.
pub fn apply_wizard_settings(path: &Path) -> Result<(), String> {
    let mut root: serde_json::Map<String, serde_json::Value> = std::fs::read(path).ok()
        .and_then(|r| serde_json::from_slice(&r).ok()).unwrap_or_default();
    let mut settings: serde_json::Map<String, serde_json::Value> = root.get("settings").and_then(|v| v.as_object()).cloned().unwrap_or_default();
    let env = |k: &str| std::env::var(k).unwrap_or_default();
    let set_bool = |settings: &mut serde_json::Map<String, serde_json::Value>, env_name: &str, key: &str| {
        match env(env_name).trim().to_lowercase().as_str() {
            "true" | "1" | "yes" | "on" => { settings.insert(key.into(), serde_json::Value::Bool(true)); }
            "false" | "0" | "no" | "off" => { settings.insert(key.into(), serde_json::Value::Bool(false)); }
            _ => {}
        }
    };
    let set_enum = |settings: &mut serde_json::Map<String, serde_json::Value>, env_name: &str, key: &str, allowed: &[&str]| {
        let v = env(env_name).trim().to_string();
        if !v.is_empty() && allowed.contains(&v.as_str()) { settings.insert(key.into(), serde_json::Value::String(v)); }
    };
    set_bool(&mut settings, "wizard_auto_start", "autoStart");
    set_bool(&mut settings, "wizard_auto_restart", "autoRestart");
    set_enum(&mut settings, "wizard_log_level", "logLevel", &["debug", "info", "warn", "error"]);
    set_enum(&mut settings, "wizard_protocol", "protocol", &["auto", "quic", "http2"]);
    root.insert("settings".into(), serde_json::Value::Object(settings));
    root.entry("version".to_string()).or_insert(serde_json::Value::from(1));
    let mut data = serde_json::to_vec_pretty(&serde_json::Value::Object(root)).map_err(|e| e.to_string())?;
    data.push(b'\n');
    crate::paths::atomic_write(path, &data, 0o600).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tmpdir(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("fncfd-config-{tag}-{}-{}", std::process::id(), crate::paths::now_ms()));
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn settings_normalize_clamps_invalid_values() {
        let mut s = Settings { protocol: "h3".into(), edge_ip_version: "9".into(), region: "  hkg  ".into(), log_level: "trace".into(), metrics_port: 70000, extra_args: "  --x  ".into(), auto_start: false, auto_restart: false };
        s.normalize();
        assert_eq!(s.protocol, "auto");
        assert_eq!(s.edge_ip_version, "");
        assert_eq!(s.log_level, "info");
        assert_eq!(s.metrics_port, 0);
        assert_eq!(s.region, "hkg");
        assert_eq!(s.extra_args, "--x");
        assert!(!s.auto_start && !s.auto_restart);
        let mut s2 = Settings { protocol: "quic".into(), edge_ip_version: "6".into(), log_level: "debug".into(), metrics_port: 20241, ..Settings::default() };
        s2.normalize();
        assert_eq!(s2.protocol, "quic");
        assert_eq!(s2.edge_ip_version, "6");
        assert_eq!(s2.log_level, "debug");
        assert_eq!(s2.metrics_port, 20241);
    }

    #[test]
    fn mask_secret_hides_token_body() {
        assert_eq!(mask_secret(""), "");
        assert_eq!(mask_secret("short"), "••••••••");
        assert_eq!(mask_secret("eyJhIjoiYWJjZGVmZ2hpams"), "eyJhIj…pams");
        assert!(!mask_secret("0123456789abcdef").contains("6789"));
    }

    #[test]
    fn tunnel_normalize_and_effective_ingress() {
        let mut t = Tunnel { id: "bad id!".into(), name: "  ".into(), kind: "weird".into(), token: "  abc  ".into(), tunnel_id: "ABC-DEF".into(), ..Tunnel::default() };
        t.normalize();
        assert!(safe_id(&t.id));
        assert_eq!(t.name, "tunnel");
        assert_eq!(t.kind, "token");
        assert_eq!(t.token, "abc");
        assert_eq!(t.tunnel_id, "abc-def");
        assert!(t.effective_ingress().is_empty());

        let mut local = Tunnel { kind: "local".into(), catch_all: "http_status:503".into(), ingress: vec![Ingress { hostname: "App.Example.com".into(), service: " http://127.0.0.1:8080 ".into(), ..Default::default() }], ..Tunnel::default() };
        local.normalize();
        assert_eq!(local.ingress[0].hostname, "app.example.com");
        let eff = local.effective_ingress();
        assert_eq!(eff.len(), 2);
        assert_eq!(eff[1].service, "http_status:503");
        let empty = Tunnel { kind: "config".into(), ..Tunnel::default() };
        assert_eq!(empty.effective_ingress()[0].service, "http_status:404");
    }

    #[test]
    fn save_and_load_roundtrip_and_unknown_fields() {
        let d = tmpdir("roundtrip");
        let path = d.join("config.json");
        let cfg = Config { version: 1, settings: Settings { log_level: "warn".into(), ..Settings::default() }, tunnels: vec![Tunnel { id: "t_abc123".into(), name: "home".into(), kind: "quick".into(), target: "http://127.0.0.1:8080".into(), ..Tunnel::default() }] };
        save(&path, &cfg).unwrap();
        let (loaded, warn) = load(&path);
        assert!(warn.is_none());
        assert_eq!(loaded.settings.log_level, "warn");
        assert_eq!(loaded.tunnels.len(), 1);
        assert_eq!(loaded.tunnels[0].name, "home");
        assert_eq!(loaded.tunnels[0].target, "http://127.0.0.1:8080");
        fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn corrupt_config_is_quarantined_not_overwritten() {
        let d = tmpdir("corrupt");
        let path = d.join("config.json");
        fs::write(&path, b"{ not json").unwrap();
        let (cfg, warn) = load(&path);
        assert!(warn.is_some());
        assert!(cfg.tunnels.is_empty());
        assert!(!path.exists());
        let backups: Vec<_> = fs::read_dir(&d).unwrap().filter_map(|e| e.ok()).collect();
        assert_eq!(backups.len(), 1);
        assert!(backups[0].file_name().to_string_lossy().contains("json.corrupt-"));
        fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn wizard_env_merges_into_settings_and_keeps_unknown_keys() {
        let d = tmpdir("wizard");
        let path = d.join("config.json");
        fs::write(&path, br#"{"version":1,"keepMe":true,"settings":{"protocol":"quic","logLevel":"info"},"tunnels":[{"id":"t_keep"}]}"#).unwrap();
        std::env::set_var("wizard_auto_start", "off");
        std::env::set_var("wizard_auto_restart", "yes");
        std::env::set_var("wizard_log_level", "debug");
        std::env::set_var("wizard_protocol", "bogus");
        apply_wizard_settings(&path).unwrap();
        for k in ["wizard_auto_start", "wizard_auto_restart", "wizard_log_level", "wizard_protocol"] { std::env::remove_var(k); }
        let v: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(v["keepMe"], true);
        assert_eq!(v["settings"]["autoStart"], false);
        assert_eq!(v["settings"]["autoRestart"], true);
        assert_eq!(v["settings"]["logLevel"], "debug");
        assert_eq!(v["settings"]["protocol"], "quic");
        assert_eq!(v["tunnels"][0]["id"], "t_keep");
        fs::remove_dir_all(&d).ok();
    }
}
