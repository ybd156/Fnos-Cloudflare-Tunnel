//! Cloudflare account login (cert.pem), remote tunnel listing/import/delete, cloudflared binary updates.
use crate::cloudflared;
use crate::config::{self, Ingress, Tunnel};
use crate::state::AppState;
use serde_json::{json, Value};
use std::process::Stdio;
use std::sync::atomic::Ordering;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};

fn url_re() -> &'static regex::Regex {
    static R: OnceLock<regex::Regex> = OnceLock::new();
    R.get_or_init(|| regex::Regex::new(r"https://dash\.cloudflare\.com/[^\s\x1b]+").unwrap())
}

pub fn start_login(st: &Arc<AppState>) -> Result<Value, String> {
    let bin = st.paths.active_cf_bin();
    if !bin.exists() { return Err("未找到 cloudflared 可执行文件".into()); }
    if st.paths.cert_file.exists() { return Err("当前已登录 Cloudflare。如需切换账号，请先退出登录。".into()); }
    let notify = {
        let mut a = st.account.lock().unwrap();
        if a.status == "waiting" { return Ok(json!({"status":"waiting","url":a.url})); }
        let n = Arc::new(tokio::sync::Notify::new());
        a.status = "waiting".into(); a.url.clear(); a.error.clear(); a.login_cancel = Some(n.clone());
        n
    };
    st.dirty("account");
    tokio::spawn(login_task(st.clone(), notify));
    Ok(json!({"status":"waiting","url":""}))
}

async fn login_task(st: Arc<AppState>, notify: Arc<tokio::sync::Notify>) {
    let bin = st.paths.active_cf_bin();
    let mut cmd = cloudflared::base_command(&st.paths, &bin);
    cmd.args(["tunnel", "login"]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => { let mut a = st.account.lock().unwrap(); a.status = "idle".into(); a.error = format!("无法启动 cloudflared：{e}"); a.login_cancel = None; drop(a); st.dirty("account"); return; }
    };
    { st.account.lock().unwrap().login_pid = child.id(); }
    let mut readers = Vec::new();
    for pipe in [child.stdout.take().map(|p| Box::new(p) as Box<dyn tokio::io::AsyncRead + Unpin + Send>), child.stderr.take().map(|p| Box::new(p) as Box<dyn tokio::io::AsyncRead + Unpin + Send>)].into_iter().flatten() {
        let st2 = st.clone();
        readers.push(tokio::spawn(async move {
            let mut lines = BufReader::new(pipe).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                st2.tunnel_log("__login__", &line);
                if let Some(m) = url_re().find(&line) {
                    let url = m.as_str().trim_end_matches(['.', ',', ')', ']']).to_string();
                    let mut a = st2.account.lock().unwrap();
                    if a.status == "waiting" && a.url != url { a.url = url; drop(a); st2.dirty("account"); }
                }
            }
        }));
    }
    // Some(true)=exited normally, Some(false)=spawn/wait error, None=cancelled.
    let result: Option<bool> = loop {
        tokio::select! {
            r = child.wait() => break Some(r.map(|s| s.success()).unwrap_or(false)),
            _ = notify.notified() => { let _ = child.kill().await; let _ = child.wait().await; break None; }
            _ = tokio::time::sleep(Duration::from_millis(500)) => {
                if st.paths.cert_file.exists() {
                    // cert.pem written — give cloudflared a moment to exit on its own.
                    match tokio::time::timeout(Duration::from_secs(3), child.wait()).await {
                        Ok(_) => break Some(true),
                        Err(_) => { let _ = child.kill().await; let _ = child.wait().await; break Some(true); }
                    }
                }
            }
        }
    };
    for r in readers { let _ = tokio::time::timeout(Duration::from_millis(500), r).await; }
    let logged_in = st.paths.cert_file.exists();
    let mut a = st.account.lock().unwrap();
    a.status = "idle".into(); a.url.clear(); a.login_pid = None; a.login_cancel = None;
    if logged_in { a.error.clear(); } else if result.is_none() { a.error.clear(); } else { a.error = "登录未完成：未检测到 cert.pem，请重试".into(); }
    drop(a);
    if logged_in { st.app("INFO", "Cloudflare 账号登录成功，证书已保存"); } else if result.is_some() { st.app("WARN", "Cloudflare 账号登录未完成"); }
    st.dirty("account");
}

pub fn cancel_login(st: &Arc<AppState>) {
    let (notify, pid) = { let mut a = st.account.lock().unwrap(); (a.login_cancel.take(), a.login_pid) };
    if let Some(p) = pid { unsafe { libc::kill(p as i32, libc::SIGTERM); } }
    if let Some(n) = notify { n.notify_one(); }
}

pub fn logout(st: &Arc<AppState>) -> Result<(), String> {
    cancel_login(st);
    if st.paths.cert_file.exists() { std::fs::remove_file(&st.paths.cert_file).map_err(|e| format!("删除证书失败：{e}"))?; }
    let mut a = st.account.lock().unwrap();
    a.status = "idle".into(); a.url.clear(); a.error.clear(); a.checks = None; a.remote = None; a.remote_at = None;
    drop(a);
    st.app("INFO", "已退出 Cloudflare 登录，cert.pem 已删除");
    st.dirty("account");
    Ok(())
}

pub async fn refresh_remote(st: &Arc<AppState>) -> Result<Value, String> {
    if !st.paths.cert_file.exists() { return Err("尚未登录 Cloudflare 账号".into()); }
    let bin = st.paths.active_cf_bin();
    let args = vec!["tunnel".to_string(), "list".into(), "--output".into(), "json".into()];
    let r = cloudflared::run_quick(&st.paths, &bin, &args, 30).await?;
    if !r.ok { return Err(format!("获取云端隧道失败：{}", r.stderr.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("cloudflared 返回错误").trim())); }
    let parsed: Value = serde_json::from_str(r.stdout.trim()).map_err(|e| format!("解析云端隧道列表失败：{e}"))?;
    let arr = parsed.as_array().cloned().unwrap_or_default();
    let mut out = Vec::new();
    for item in arr {
        if item.get("deletedAt").and_then(|v| v.as_str()).map(|s| !s.is_empty()).unwrap_or(false) { continue; }
        let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let id = item.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let conns = item.get("connections").map(|c| if let Some(a) = c.as_array() { a.len() as u64 } else { c.as_u64().unwrap_or(0) }).unwrap_or(0);
        let created = item.get("createdAt").or_else(|| item.get("created_at")).and_then(|v| v.as_str()).unwrap_or("").chars().take(10).collect::<String>();
        if !name.is_empty() { out.push(json!({"name":name,"id":id,"connections":conns,"created":created})); }
    }
    let mut a = st.account.lock().unwrap();
    a.remote = Some(Value::Array(out.clone())); a.remote_at = Some(crate::paths::now_iso());
    drop(a);
    st.dirty("account");
    Ok(Value::Array(out))
}

pub async fn delete_remote(st: &Arc<AppState>, name: &str) -> Result<(), String> {
    if !config::valid_tunnel_name(name) { return Err("隧道名称无效".into()); }
    let bin = st.paths.active_cf_bin();
    let args = vec!["tunnel".to_string(), "delete".into(), "-f".into(), name.to_string()];
    let r = cloudflared::run_quick(&st.paths, &bin, &args, 30).await?;
    if !r.ok { return Err(format!("删除云端隧道失败：{}", r.stderr.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("cloudflared 返回错误").trim())); }
    st.app("INFO", &format!("已删除云端隧道 {name}"));
    if let Some(a) = st.account.lock().unwrap().remote.as_mut().and_then(|v| v.as_array_mut()) { a.retain(|x| x.get("name").and_then(|n| n.as_str()) != Some(name)); }
    st.dirty("account");
    Ok(())
}

pub async fn import_remote(st: &Arc<AppState>, name: &str) -> Result<Tunnel, String> {
    let cached = { let g = st.account.lock().unwrap(); g.remote.clone() };
    let remote = match cached { Some(v) => v, None => refresh_remote(st).await? };
    let item = remote.as_array().and_then(|a| a.iter().find(|x| x.get("name").and_then(|n| n.as_str()) == Some(name)).cloned()).ok_or_else(|| format!("云端隧道列表中找不到 {name}，请先刷新列表"))?;
    let id = item.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let exists = st.cfg.lock().unwrap().tunnels.iter().any(|t| t.kind == "local" && (t.tunnel_id == id || t.tunnel_name == name));
    if exists { return Err(format!("隧道 {name} 已经导入过了")); }
    let mut t = Tunnel::default();
    t.id = config::new_id(); t.kind = "local".into(); t.name = name.to_string(); t.tunnel_name = name.to_string(); t.tunnel_id = id.clone();
    t.credentials_file = st.paths.credential_file(&id).to_string_lossy().to_string();
    t.ingress = vec![Ingress::default()];
    t.normalize();
    {
        let mut cfg = st.cfg.lock().unwrap();
        cfg.tunnels.push(t.clone());
        if let Err(e) = st.save(&cfg) { cfg.tunnels.retain(|x| x.id != t.id); return Err(format!("保存配置失败：{e}")); }
    }
    st.app("INFO", &format!("已导入云端隧道 {name}"));
    st.dirty("tunnels");
    Ok(t)
}

pub async fn run_checks(st: &Arc<AppState>) -> Value {
    { let mut a = st.account.lock().unwrap(); if a.checking { return Value::Null; } a.checking = true; }
    st.dirty("account");
    let checks = crate::dns::netcheck().await;
    let mut a = st.account.lock().unwrap();
    a.checking = false; a.checks = Some(checks.clone());
    drop(a);
    st.dirty("account");
    checks
}

pub async fn update_binary(st: &Arc<AppState>) -> Result<Value, String> {
    if st.binary_busy.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() { return Err("正在更新 cloudflared，请稍候".into()); }
    let result = update_binary_inner(st).await;
    st.binary_busy.store(false, Ordering::SeqCst);
    st.dirty("binary");
    result
}

/// Download routes for the official GitHub release asset. Mirrors only proxy
/// the same URL; every response is still checked for ELF magic, size and a
/// runnable `--version` before it can replace anything.
fn with_mirrors(official: &str) -> Vec<(String, String)> {
    let mut out = vec![("GitHub 官方".to_string(), official.to_string())];
    let prefixes: Vec<String> = match std::env::var("FNCFD_UPDATE_MIRRORS") {
        Ok(v) if !v.trim().is_empty() => v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(),
        _ => vec![
            "https://gh-proxy.com".into(),
            "https://gh-proxy.org".into(),
            "https://ghfast.top".into(),
            "https://ghproxy.net".into(),
            "https://hub.gitmirror.com".into(),
            "https://ghproxy.cc".into(),
            "https://mirror.ghproxy.com".into(),
        ],
    };
    for (i, prefix) in prefixes.iter().enumerate() {
        let p = prefix.trim_end_matches('/');
        if p.is_empty() { continue; }
        out.push((format!("加速线路 {}", i + 1), format!("{p}/{official}")));
    }
    out
}

fn update_candidates(asset: &str) -> Vec<(String, String)> {
    let official = format!("https://github.com/cloudflare/cloudflared/releases/latest/download/{asset}");
    with_mirrors(&official)
}

async fn latest_remote_version(client: &reqwest::Client) -> Option<String> {
    // Query the latest tag through the official API and mirrors concurrently;
    // if every line fails we simply fall through to a full download.
    let api = "https://api.github.com/repos/cloudflare/cloudflared/releases/latest";
    let mut set = tokio::task::JoinSet::new();
    for (_, url) in with_mirrors(api) {
        let c = client.clone();
        set.spawn(async move {
            let resp = match tokio::time::timeout(Duration::from_secs(5), c.get(&url).header("Accept", "application/vnd.github+json").send()).await {
                Ok(Ok(r)) if r.status().is_success() => r,
                _ => return None,
            };
            if let Ok(Ok(v)) = tokio::time::timeout(Duration::from_secs(5), resp.json::<Value>()).await {
                if let Some(tag) = v.get("tag_name").and_then(|x| x.as_str()) {
                    let tag = tag.trim().trim_start_matches('v');
                    if !tag.is_empty() { return Some(tag.to_string()); }
                }
            }
            None
        });
    }
    let mut found = None;
    while let Some(joined) = set.join_next().await {
        if let Ok(Some(v)) = joined { found = Some(v); break; }
    }
    set.abort_all();
    found
}

async fn fetch_candidate(client: &reqwest::Client, url: &str) -> Result<bytes::Bytes, String> {
    let resp = tokio::time::timeout(Duration::from_secs(180), client.get(url).send()).await
        .map_err(|_| "连接超时".to_string())?.map_err(|e| e.to_string())?;
    if !resp.status().is_success() { return Err(format!("HTTP {}", resp.status().as_u16())); }
    let bytes = tokio::time::timeout(Duration::from_secs(180), resp.bytes()).await
        .map_err(|_| "下载超时".to_string())?.map_err(|e| e.to_string())?;
    if bytes.len() < 1_000_000 || !bytes.starts_with(b"\x7fELF") { return Err("不是有效的 cloudflared 可执行文件".into()); }
    Ok(bytes)
}

async fn update_binary_inner(st: &Arc<AppState>) -> Result<Value, String> {
    let asset = format!("cloudflared-linux-{}", cloudflared::arch_slug());
    let client = reqwest::Client::builder().connect_timeout(Duration::from_secs(8)).timeout(Duration::from_secs(240)).redirect(reqwest::redirect::Policy::limited(8)).user_agent("fncfd-rust").build().map_err(|e| e.to_string())?;
    if let Some(latest) = latest_remote_version(&client).await {
        if let Some(cur) = cloudflared::version_of(&st.paths.active_cf_bin()).await {
            if !cloudflared::version_gt(&latest, &cur) {
                let info = cloudflared::binary_info(&st.paths).await;
                st.app("INFO", &format!("cloudflared 已是最新版本 {cur}（远端 {latest}）"));
                return Ok(serde_json::to_value(info).unwrap_or(Value::Null));
            }
            st.app("INFO", &format!("发现 cloudflared 新版本 {latest}（当前 {cur}）"));
        }
    }
    let candidates = update_candidates(&asset);
    st.app("INFO", &format!("开始下载最新 cloudflared：{asset}（{} 条线路并发）", candidates.len()));
    let mut set = tokio::task::JoinSet::new();
    for (i, (label, url)) in candidates.into_iter().enumerate() {
        let c = client.clone();
        set.spawn(async move {
            let r = fetch_candidate(&c, &url).await;
            (i, label, r)
        });
    }
    let mut errors: Vec<String> = Vec::new();
    let mut chosen: Option<(String, bytes::Bytes)> = None;
    while let Some(joined) = set.join_next().await {
        match joined {
            Ok((_, label, Ok(bytes))) => { chosen = Some((label, bytes)); break; }
            Ok((_, label, Err(e))) => {
                errors.push(format!("{label}: {e}"));
            }
            Err(e) => errors.push(format!("下载任务异常：{e}")),
        }
    }
    set.abort_all();
    let (via, bytes) = chosen.ok_or_else(|| format!("所有更新线路均失败：{}", if errors.is_empty() { "无可用线路".into() } else { errors.join("；") }))?;
    st.app("INFO", &format!("已通过 {via} 获取 cloudflared（{:.1} MB）", bytes.len() as f64 / 1_048_576.0));
    let dir = st.paths.cf_bin_updated.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| st.paths.pkg_var.clone());
    let _ = std::fs::create_dir_all(&dir);
    let tmp = dir.join(format!("cloudflared.tmp.{}", std::process::id()));
    std::fs::write(&tmp, &bytes).map_err(|e| format!("写入失败：{e}"))?;
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755));
    }
    let ver = cloudflared::version_of(&tmp).await;
    if ver.is_none() { let _ = std::fs::remove_file(&tmp); return Err("新下载的 cloudflared 无法运行（与当前系统架构不兼容？）".into()); }
    let builtin = cloudflared::version_of(&st.paths.cf_bin).await;
    if let (Some(v), Some(b)) = (ver.as_deref(), builtin.as_deref()) {
        if !cloudflared::version_gt(v, b) {
            let _ = std::fs::remove_file(&tmp);
            let info = cloudflared::binary_info(&st.paths).await;
            st.app("INFO", &format!("cloudflared 已是最新版本 {}", info.version));
            return Ok(serde_json::to_value(info).unwrap_or(Value::Null));
        }
    }
    std::fs::rename(&tmp, &st.paths.cf_bin_updated).map_err(|e| { let _ = std::fs::remove_file(&tmp); format!("安装失败：{e}") })?;
    let _ = std::fs::write(&st.paths.cf_version_file, format!("{}\n", ver.clone().unwrap_or_default()));
    st.paths.invalidate_cf_bin_cache();
    let info = cloudflared::binary_info(&st.paths).await;
    st.app("INFO", &format!("cloudflared 已更新到 {}", info.version));
    Ok(serde_json::to_value(info).unwrap_or(Value::Null))
}

pub fn reset_binary(st: &Arc<AppState>) -> Result<(), String> {
    if st.paths.cf_bin_updated.exists() { std::fs::remove_file(&st.paths.cf_bin_updated).map_err(|e| format!("删除更新副本失败：{e}"))?; }
    crate::paths::unlink_quiet(&st.paths.cf_version_file);
    st.paths.invalidate_cf_bin_cache();
    st.app("INFO", "已恢复使用内置 cloudflared（运行中的隧道需手动重启）");
    st.dirty("binary");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_candidates_include_official_and_mirrors() {
        std::env::remove_var("FNCFD_UPDATE_MIRRORS");
        let c = update_candidates("cloudflared-linux-amd64");
        assert_eq!(c[0].0, "GitHub 官方");
        assert!(c[0].1.starts_with("https://github.com/cloudflare/cloudflared/releases/latest/download/"));
        assert!(c.len() >= 4, "expected several acceleration routes, got {}", c.len());
        for (_, url) in &c[1..] {
            assert!(url.starts_with("https://"), "{url}");
            assert!(url.ends_with("/https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-linux-amd64"), "{url}");
        }
    }
}
