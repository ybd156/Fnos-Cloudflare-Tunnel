//! Shared application state: config, runtime status per tunnel, log rings, event fan-out.
use crate::config::{Config, Settings, Tunnel};
use crate::logs::Ring;
use crate::paths::Paths;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use tokio::sync::{broadcast, Notify};

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Transfer { pub interrupted: u64, pub too_large: u64, pub reset: u64 }

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct OriginCheck { pub hostname: String, pub service: String, pub ok: bool, pub error: String, pub ms: u64 }

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct DnsReport { pub status: String, pub message: String, pub routed: Vec<String>, pub already_ok: Vec<String>, pub failed: Vec<String> }

#[derive(Clone, Debug)]
pub struct Runtime {
    pub status: String,
    pub pid: Option<u32>,
    pub started_at: Option<String>,
    pub stopped_at: Option<String>,
    pub attempts: u32,
    pub last_exit_code: Option<i32>,
    pub last_exit_at: Option<String>,
    pub last_error: String,
    pub url: Option<String>,
    pub origins: Vec<OriginCheck>,
    pub origins_at: Option<String>,
    pub dns: DnsReport,
    pub transfer: Transfer,
    pub next_restart_at: Option<String>,
    pub want_running: bool,
    pub cancel: Option<Arc<Notify>>,
    pub registered: bool,
}
impl Default for Runtime {
    fn default() -> Self {
        Runtime { status: "stopped".into(), pid: None, started_at: None, stopped_at: None, attempts: 0, last_exit_code: None, last_exit_at: None, last_error: String::new(), url: None, origins: Vec::new(), origins_at: None, dns: DnsReport::default(), transfer: Transfer::default(), next_restart_at: None, want_running: false, cancel: None, registered: false }
    }
}

#[derive(Clone, Default, Debug, serde::Serialize)]
pub struct Checks { pub logged_in: bool, pub status: String, pub url: String, pub error: String }

#[derive(Clone, Default, Debug)]
pub struct AccountState {
    pub status: String, // idle | waiting
    pub url: String,
    pub error: String,
    pub checks: Option<Value>,
    pub checking: bool,
    pub login_pid: Option<u32>,
    pub login_cancel: Option<Arc<Notify>>,
    pub remote: Option<Value>,
    pub remote_at: Option<String>,
}

pub struct AppState {
    pub paths: Paths,
    pub cfg: Mutex<Config>,
    pub runtimes: Mutex<HashMap<String, Runtime>>,
    pub rings: Mutex<HashMap<String, Arc<Ring>>>,
    pub app_log: Arc<Ring>,
    pub tx: broadcast::Sender<String>,
    pub started_at: String,
    pub account: Mutex<AccountState>,
    pub binary_busy: AtomicBool,
    pub account_busy: AtomicBool,
    pub version: String,
}

impl AppState {
    pub fn new(paths: Paths) -> Arc<Self> {
        let (cfg, warn) = crate::config::load(&paths.config_file);
        let (tx, _) = broadcast::channel::<String>(1024);
        let app_log = Arc::new(Ring::new(2000));
        app_log.seed_file(&paths.app_log, crate::paths::MAX_TAIL_BYTES, 300);
        let st = Arc::new(AppState {
            paths, cfg: Mutex::new(cfg), runtimes: Mutex::new(HashMap::new()), rings: Mutex::new(HashMap::new()),
            app_log, tx, started_at: crate::paths::now_iso(), account: Mutex::new(AccountState::default()),
            binary_busy: AtomicBool::new(false), account_busy: AtomicBool::new(false), version: crate::VERSION.to_string(),
        });
        if let Some(w) = warn { st.app("WARN", &w); }
        st
    }

    pub fn emit(&self, v: Value) { let _ = self.tx.send(v.to_string()); }
    pub fn dirty(&self, scope: &str) { self.emit(json!({"type":"dirty","scope":scope})); }

    pub fn app(&self, level: &str, msg: &str) {
        let line = format!("[{}] {:<5} {}", crate::paths::now_hms(), level, msg);
        let _ = crate::paths::append_private(&self.paths.app_log, &line, crate::paths::MAX_APP_LOG_BYTES);
        let item = self.app_log.push(&line);
        self.emit(json!({"type":"app-log","line":item}));
    }

    pub fn ring(&self, id: &str) -> Arc<Ring> {
        let mut g = self.rings.lock().unwrap();
        g.entry(id.to_string()).or_insert_with(|| {
            let r = Arc::new(Ring::new(2000));
            r.seed_file(&self.paths.tunnel_log(id), crate::paths::MAX_TAIL_BYTES, 300);
            r
        }).clone()
    }

    pub fn tunnel_log(&self, id: &str, line: &str) {
        let ring = self.ring(id);
        let _ = crate::paths::append_private(&self.paths.tunnel_log(id), line, crate::paths::MAX_TUNNEL_LOG_BYTES);
        let item = ring.push(line);
        self.emit(json!({"type":"tunnel-log","id":id,"line":item}));
    }

    pub fn tunnel(&self, id: &str) -> Option<Tunnel> { self.cfg.lock().unwrap().tunnels.iter().find(|t| t.id == id).cloned() }
    pub fn settings(&self) -> Settings { self.cfg.lock().unwrap().settings.clone() }

    pub fn save(&self, cfg: &Config) -> std::io::Result<()> { crate::config::save(&self.paths.config_file, cfg) }

    pub fn rt(&self, id: &str) -> Runtime {
        self.runtimes.lock().unwrap().get(id).cloned().unwrap_or_default()
    }

    pub fn snapshot(&self) -> Value {
        let cfg = self.cfg.lock().unwrap().clone();
        let rts = self.runtimes.lock().unwrap();
        let tunnels: Vec<Value> = cfg.tunnels.iter().map(|t| tunnel_view(&cfg.settings, t, rts.get(&t.id).unwrap_or(&Runtime::default()))).collect();
        let logged_in = self.paths.cert_file.exists();
        let acc = self.account.lock().unwrap();
        json!({
            "tunnels": tunnels,
            "settings": cfg.settings,
            "account": {"loggedIn": logged_in, "status": acc.status, "url": acc.url, "error": acc.error, "checking": acc.checking, "checks": acc.checks, "certPath": self.paths.cert_file.to_string_lossy(), "remote": acc.remote.clone().unwrap_or(Value::Array(vec![])), "remoteAt": acc.remote_at},
            "serverTime": crate::paths::now_iso(),
        })
    }
}

pub fn tunnel_view(s: &Settings, t: &Tunnel, rt: &Runtime) -> Value {
    let status = if rt.status.is_empty() { "stopped".to_string() } else { rt.status.clone() };
    let origins: Vec<Value> = rt.origins.iter().map(|o| json!({"hostname":o.hostname,"service":o.service,"ok":o.ok,"error":o.error,"ms":o.ms})).collect();
    json!({
        "id": t.id, "name": t.name, "type": t.kind, "enabled": t.enabled,
        "status": status, "pid": rt.pid, "startedAt": rt.started_at, "stoppedAt": rt.stopped_at,
        "note": t.note, "tunnelName": t.tunnel_name, "tunnelId": t.tunnel_id,
        "target": t.target, "quickHostname": t.quick_hostname, "url": rt.url,
        "ingress": t.ingress.iter().map(|r| json!({"hostname":r.hostname,"path":r.path,"service":r.service,"noTLSVerify":r.no_tls_verify,"originServerName":r.origin_server_name,"httpHostHeader":r.http_host_header})).collect::<Vec<_>>(),
        "catchAll": t.catch_all,
        "origins": origins, "originsAt": rt.origins_at,
        "dnsStatus": if rt.dns.status.is_empty() { if t.kind == "local" { "idle" } else { "skipped" } } else { &rt.dns.status },
        "dnsMessage": rt.dns.message, "dnsResults": {"routed": rt.dns.routed, "alreadyOk": rt.dns.already_ok, "failed": rt.dns.failed},
        "attempts": rt.attempts, "lastExitCode": rt.last_exit_code, "lastExitAt": rt.last_exit_at, "lastError": rt.last_error,
        "nextRestartAt": rt.next_restart_at,
        "autoStart": t.auto_start, "autoDns": t.auto_dns, "autoRestart": s.auto_restart, "extraArgs": t.extra_args,
        "transfer": {"interrupted": rt.transfer.interrupted, "tooLarge": rt.transfer.too_large, "reset": rt.transfer.reset},
        "tokenMasked": crate::config::mask_secret(&t.token), "hasToken": !t.token.is_empty(),
        "credentialsFile": t.credentials_file, "configFile": t.config_file,
    })
}
