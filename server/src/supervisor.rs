//! Process supervisor: one async task per tunnel, restart backoff, log pumping.
use crate::cloudflared;
use crate::state::AppState;
use crate::paths::{RESTART_BASE_MS, RESTART_MAX_ATTEMPTS, RESTART_MAX_MS, RESTART_STABLE_MS};
use std::process::Stdio;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::sync::Notify;

fn quick_url_re() -> &'static regex::Regex {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"https://[a-z0-9][a-z0-9-]*\.trycloudflare\.com").unwrap())
}

pub fn start(st: &Arc<AppState>, id: &str) -> Result<(), String> {
    let t = st.tunnel(id).ok_or_else(|| "隧道不存在".to_string())?;
    let notify = {
        let mut rts = st.runtimes.lock().unwrap();
        let rt = rts.entry(id.to_string()).or_default();
        if rt.status == "stopping" { return Err("隧道正在停止中，请稍候".into()); }
        if rt.status == "running" || rt.status == "starting" { return Ok(()); }
        if rt.want_running && rt.cancel.is_some() { return Ok(()); } // waiting for auto-restart
        if !t.enabled { return Err("隧道已禁用，请先启用".into()); }
        let n = Arc::new(Notify::new());
        rt.want_running = true; rt.status = "starting".into(); rt.last_error.clear(); rt.attempts = 0; rt.next_restart_at = None; rt.stopped_at = None; rt.pid = None; rt.cancel = Some(n.clone()); rt.registered = false;
        n
    };
    st.dirty("tunnels");
    tokio::spawn(supervise(st.clone(), id.to_string(), notify));
    Ok(())
}

pub fn stop(st: &Arc<AppState>, id: &str) -> Result<(), String> {
    let (notify, pid) = {
        let mut rts = st.runtimes.lock().unwrap();
        let rt = rts.entry(id.to_string()).or_default();
        if rt.cancel.is_none() && rt.pid.is_none() {
            if rt.status != "stopped" { rt.status = "stopped".into(); rt.want_running = false; rt.next_restart_at = None; }
            (None, None)
        } else {
            rt.want_running = false;
            if rt.pid.is_some() || rt.status == "starting" || rt.status == "running" || rt.status == "error" { rt.status = "stopping".into(); }
            rt.next_restart_at = None;
            (rt.cancel.clone(), rt.pid)
        }
    };
    if let Some(p) = pid { unsafe { libc::kill(p as i32, libc::SIGTERM); } }
    if let Some(n) = notify { n.notify_one(); }
    st.dirty("tunnels");
    Ok(())
}

pub async fn stop_and_wait(st: &Arc<AppState>, id: &str, timeout_ms: u64) -> bool {
    let _ = stop(st, id);
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    loop {
        let (status, pid) = { let rts = st.runtimes.lock().unwrap(); let rt = rts.get(id); (rt.map(|r| r.status.clone()).unwrap_or_else(|| "stopped".into()), rt.and_then(|r| r.pid)) };
        if status == "stopped" || (status == "error" && pid.is_none()) { return true; }
        if Instant::now() >= deadline { return false; }
        tokio::time::sleep(Duration::from_millis(80)).await;
    }
}

pub async fn restart(st: &Arc<AppState>, id: &str) -> Result<(), String> {
    if st.tunnel(id).is_none() { return Err("隧道不存在".into()); }
    let _ = stop_and_wait(st, id, 6000).await;
    start(st, id)
}

async fn pump<R: AsyncRead + Unpin + Send + 'static>(st: Arc<AppState>, id: String, reader: R) {
    let mut lines = BufReader::new(reader).lines();
    loop {
        match lines.next_line().await {
            Ok(Some(line)) => {
                st.tunnel_log(&id, &line);
                let mut changed = false;
                {
                    let mut rts = st.runtimes.lock().unwrap();
                    if let Some(rt) = rts.get_mut(&id) {
                        if line.contains("Request Entity Too Large") || line.contains("status=413") { rt.transfer.too_large += 1; }
                        if line.contains("connection reset by peer") { rt.transfer.reset += 1; }
                        if line.contains("unexpected EOF") || line.contains("stream error") || line.contains("interrupted") { rt.transfer.interrupted += 1; }
                        if rt.url.is_none() {
                            if let Some(m) = quick_url_re().find(&line) { rt.url = Some(m.as_str().to_string()); changed = true; }
                        }
                        if !rt.registered && (line.contains("Registered tunnel connection") || rt.url.is_some()) {
                            rt.registered = true;
                            if rt.status == "starting" { rt.status = "running".into(); changed = true; }
                        }
                    }
                }
                if changed { st.dirty("tunnels"); }
            }
            _ => break,
        }
    }
}

async fn supervise(st: Arc<AppState>, id: String, notify: Arc<Notify>) {
    loop {
        // Stop requested before spawning?
        {
            let rts = st.runtimes.lock().unwrap();
            if let Some(rt) = rts.get(&id) { if !rt.want_running { drop(rts); finish_stopped(&st, &id, None); return; } } else { return; }
        }
        let t = match st.tunnel(&id) { Some(t) => t, None => { finish_stopped(&st, &id, None); return; } };
        let s = st.settings();
        let p = st.paths.clone();
        let bin = p.active_cf_bin();
        if !bin.exists() {
            set_error(&st, &id, "未找到 cloudflared 可执行文件，请重新安装应用或恢复内置版本".into(), false);
            return;
        }
        // Materialise config.yml for tunnels that need one.
        if t.kind == "local" || (t.kind == "config" && t.config_file.is_empty()) {
            let path = p.tunnel_config(&id);
            if let Some(dir) = path.parent() { let _ = std::fs::create_dir_all(dir); }
            let yml = cloudflared::render_config_yml(&p, &t, &s);
            if let Err(e) = crate::paths::write_private(&path, yml.as_bytes()) { st.app("WARN", &format!("写入隧道配置失败：{e}")); }
        }
        if t.kind == "local" && t.auto_dns && !t.tunnel_id.is_empty() {
            let _ = crate::dns::ensure(&st, &id).await;
        }
        // Re-check cancellation after awaits above.
        { let rts = st.runtimes.lock().unwrap(); if !rts.get(&id).map(|r| r.want_running).unwrap_or(false) { drop(rts); finish_stopped(&st, &id, None); return; } }

        let args = cloudflared::run_args(&p, &t, &s);
        let mut shown = args.join(" ");
        if !t.token.is_empty() { shown = shown.replace(&t.token, "••••••"); }
        st.app("INFO", &format!("启动隧道 {} ({}) · cloudflared {}", t.name, id, shown));
        let mut cmd = cloudflared::base_command(&p, &bin);
        // Keep the token out of argv (/proc/<pid>/cmdline is world-readable).
        if t.kind == "token" { cmd.env("TUNNEL_TOKEN", &t.token); }
        cmd.args(&args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                let msg = format!("无法启动 cloudflared：{e}");
                st.app("ERROR", &msg);
                if should_restart(&st, &id) { if backoff(&st, &id, &notify, &msg).await { continue; } }
                set_error(&st, &id, msg, false);
                return;
            }
        };
        let pid = child.id();
        let started = Instant::now();
        {
            let mut rts = st.runtimes.lock().unwrap();
            let rt = rts.entry(id.clone()).or_default();
            rt.pid = pid; rt.status = "starting".into(); rt.started_at = Some(crate::paths::now_iso()); rt.registered = false; rt.url = None;
        }
        st.dirty("tunnels");
        let mut readers = Vec::new();
        if let Some(out) = child.stdout.take() { readers.push(tokio::spawn(pump(st.clone(), id.clone(), out))); }
        if let Some(err) = child.stderr.take() { readers.push(tokio::spawn(pump(st.clone(), id.clone(), err))); }

        let mut cancelled = false;
        let exit_status = tokio::select! {
            r = child.wait() => r.ok(),
            _ = notify.notified() => {
                cancelled = true;
                let _ = child.kill().await;
                let _ = child.wait().await;
                None
            }
        };
        for r in readers { let _ = tokio::time::timeout(Duration::from_secs(1), r).await; }
        let code = exit_status.and_then(|s| s.code());
        let uptime = started.elapsed().as_millis() as u64;
        let want = { st.runtimes.lock().unwrap().get(&id).map(|r| r.want_running).unwrap_or(false) };
        if cancelled || !want {
            finish_stopped(&st, &id, code);
            st.app("INFO", &format!("隧道 {} 已停止（退出码 {}）", id, code.map(|c| c.to_string()).unwrap_or_else(|| "-".into())));
            return;
        }
        // Unexpected exit while we still want it running.
        let msg = format!("cloudflared 进程意外退出（退出码 {}）", code.map(|c| c.to_string()).unwrap_or_else(|| "signal".into()));
        st.app("WARN", &format!("隧道 {id} {msg}"));
        {
            let mut rts = st.runtimes.lock().unwrap();
            if let Some(rt) = rts.get_mut(&id) { rt.pid = None; rt.last_exit_code = code; rt.last_exit_at = Some(crate::paths::now_iso()); rt.last_error = msg.clone(); if uptime >= RESTART_STABLE_MS { rt.attempts = 0; } }
        }
        if should_restart(&st, &id) {
            if backoff(&st, &id, &notify, &msg).await { continue; }
            // Cancelled during backoff.
            finish_stopped(&st, &id, code);
            return;
        }
        set_error(&st, &id, msg, false);
        return;
    }
}

fn should_restart(st: &Arc<AppState>, id: &str) -> bool {
    let s = st.settings();
    let t = st.tunnel(id);
    let attempts = st.runtimes.lock().unwrap().get(id).map(|r| r.attempts).unwrap_or(0);
    s.auto_restart && t.map(|t| t.enabled).unwrap_or(false) && attempts < RESTART_MAX_ATTEMPTS
}

/// Wait before the next attempt. Returns true to continue, false when cancelled.
async fn backoff(st: &Arc<AppState>, id: &str, notify: &Arc<Notify>, msg: &str) -> bool {
    let attempts = {
        let mut rts = st.runtimes.lock().unwrap();
        let rt = match rts.get_mut(id) { Some(r) => r, None => return false };
        if !rt.want_running { return false; }
        rt.attempts += 1;
        rt.status = "error".into();
        rt.last_error = format!("{msg}；{} 秒后进行第 {} 次重启", delay_secs(rt.attempts), rt.attempts);
        rt.next_restart_at = Some(crate::paths::format_iso((crate::paths::now_ms() + delay_ms(rt.attempts) as i64) / 1000, 0));
        rt.attempts
    };
    let _ = attempts;
    st.dirty("tunnels");
    let wait = Duration::from_millis(delay_ms(attempts));
    tokio::select! {
        _ = tokio::time::sleep(wait) => {
            let ok = st.runtimes.lock().unwrap().get(id).map(|r| r.want_running).unwrap_or(false);
            if ok { let mut rts = st.runtimes.lock().unwrap(); if let Some(rt) = rts.get_mut(id) { rt.status = "starting".into(); rt.next_restart_at = None; } drop(rts); st.dirty("tunnels"); }
            ok
        }
        _ = notify.notified() => false,
    }
}

fn delay_ms(attempt: u32) -> u64 {
    let shift = attempt.saturating_sub(1).min(10);
    (RESTART_BASE_MS.saturating_mul(1u64 << shift)).min(RESTART_MAX_MS)
}
fn delay_secs(attempt: u32) -> u64 { delay_ms(attempt) / 1000 }

fn finish_stopped(st: &Arc<AppState>, id: &str, code: Option<i32>) {
    {
        let mut rts = st.runtimes.lock().unwrap();
        let rt = rts.entry(id.to_string()).or_default();
        rt.pid = None; rt.want_running = false; rt.status = "stopped".into(); rt.stopped_at = Some(crate::paths::now_iso()); rt.started_at = None; rt.next_restart_at = None; rt.attempts = 0; rt.cancel = None; rt.registered = false;
        if code.is_some() { rt.last_exit_code = code; rt.last_exit_at = Some(crate::paths::now_iso()); }
    }
    st.dirty("tunnels");
}

fn set_error(st: &Arc<AppState>, id: &str, msg: String, keep_cancel: bool) {
    {
        let mut rts = st.runtimes.lock().unwrap();
        let rt = rts.entry(id.to_string()).or_default();
        rt.pid = None; rt.want_running = false; rt.status = "error".into(); rt.last_error = msg; rt.next_restart_at = None; rt.started_at = None; rt.stopped_at = Some(crate::paths::now_iso());
        if !keep_cancel { rt.cancel = None; }
    }
    st.dirty("tunnels");
}

/// Kill any child processes still owned by this daemon and mark them stopped.
pub fn shutdown_all(st: &Arc<AppState>) {
    let pids: Vec<i32> = {
        let mut rts = st.runtimes.lock().unwrap();
        rts.values_mut().filter_map(|rt| { rt.want_running = false; if let Some(c) = rt.cancel.take() { c.notify_one(); } rt.pid.take().map(|p| p as i32) }).collect()
    };
    for pid in pids { unsafe { libc::kill(pid, libc::SIGTERM); } }
}

pub fn auto_start(st: &Arc<AppState>) {
    let (s, list) = { let c = st.cfg.lock().unwrap(); (c.settings.clone(), c.tunnels.clone()) };
    if !s.auto_start { return; }
    for t in list { if t.enabled && t.auto_start { if let Err(e) = start(st, &t.id) { st.app("WARN", &format!("自动启动 {} 失败：{e}", t.name)); } } }
}
