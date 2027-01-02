//! Self-update helpers for the fnOS package itself.
//!
//! fnOS does not expose a supported in-app upgrade API to third-party packages,
//! so the runtime only checks GitHub Releases, downloads the matching `.fpk`
//! into `<pkg_var>/updates/` and lets the user install it from App Center.
use crate::paths::Paths;
use crate::state::AppState;
use flate2::read::GzDecoder;
use serde_json::{json, Value};
use std::io::Read;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;
use tokio::task::JoinSet;

const REPO: &str = "ybd156/Fnos-Cloudflare-Tunnel";
const MIN_FPK_BYTES: usize = 5_000_000;

fn brief(e: &dyn std::fmt::Display) -> String {
    let s = format!("{e}");
    if s.chars().count() > 100 { s.chars().take(100).collect::<String>() + "…" } else { s }
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(300))
        .redirect(reqwest::redirect::Policy::limited(10))
        .user_agent("fncfd-rust")
        .build()
        .map_err(|e| format!("初始化 HTTP 客户端失败：{}", brief(&e)))
}

/// Parses the release version into `(year, month, day, scheme, sequence)`.
///
/// Current format: `YYYY.MDD.N` — year, month (1-12, no leading zero) + two-digit
/// day, and N is the Nth build that day. Example: 2027.102.1 = 2027-01-02, build 1.
/// Legacy format `YYYYMMDD.N` is still understood for upgrades; on the same date a
/// current-format release outranks any legacy one.
pub fn parse_ver(v: &str) -> Option<(u32, u32, u32, u8, u32)> {
    let s = v.trim().trim_start_matches('v').trim();
    let parts: Vec<&str> = s.split('.').collect();
    let digits = |x: &str| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit());
    let valid_date = |m: u32, d: u32| (1..=12).contains(&m) && (1..=31).contains(&d);
    match parts.as_slice() {
        [y, md, seq] => {
            if y.len() != 4 || !digits(y) || !digits(seq) || !(3..=4).contains(&md.len()) || !digits(md) || md.starts_with('0') { return None; }
            let year: u32 = y.parse().ok()?;
            let md: u32 = md.parse().ok()?;
            let (month, day) = (md / 100, md % 100);
            if !valid_date(month, day) { return None; }
            let seq: u32 = seq.parse().ok()?;
            if seq == 0 { return None; }
            Some((year, month, day, 1, seq))
        }
        [date, seq] => {
            if date.len() != 8 || !digits(date) || !digits(seq) { return None; }
            let year: u32 = date[0..4].parse().ok()?;
            let month: u32 = date[4..6].parse().ok()?;
            let day: u32 = date[6..8].parse().ok()?;
            if !valid_date(month, day) { return None; }
            let seq: u32 = seq.parse().ok()?;
            if seq == 0 { return None; }
            Some((year, month, day, 0, seq))
        }
        _ => None,
    }
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_ver(latest), parse_ver(current)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

async fn fetch_release_one(client: &reqwest::Client, url: &str) -> Result<Value, String> {
    let res = tokio::time::timeout(
        Duration::from_secs(10),
        client.get(url).header("Accept", "application/vnd.github+json").header("X-GitHub-Api-Version", "2022-11-28").send(),
    ).await;
    match res {
        Ok(Ok(r)) => {
            let st = r.status();
            if st.is_success() {
                match tokio::time::timeout(Duration::from_secs(15), r.json::<Value>()).await {
                    Ok(Ok(v)) => {
                        if v.get("tag_name").and_then(|x| x.as_str()).map(|s| !s.trim().is_empty()).unwrap_or(false) {
                            Ok(v)
                        } else {
                            Err(String::from("响应缺少版本信息"))
                        }
                    }
                    Ok(Err(e)) => Err(format!("解析响应失败：{}", brief(&e))),
                    Err(_) => Err(String::from("读取响应超时")),
                }
            } else if st.as_u16() == 404 {
                Err(String::from("仓库尚未发布任何 Release"))
            } else {
                Err(format!("HTTP {}", st.as_u16()))
            }
        }
        Ok(Err(e)) => Err(format!("连接失败：{}", brief(&e))),
        Err(_) => Err(String::from("连接超时")),
    }
}

/// Queries the latest Release through the official GitHub API and every
/// acceleration prefix concurrently. Mirrors only proxy the same API URL;
/// the first valid JSON response wins, so a blocked or slow api.github.com
/// does not prevent update checks.
async fn fetch_release(client: &reqwest::Client) -> Result<Value, String> {
    let api = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let candidates = build_candidates(&api);
    let mirror_count = candidates.len().saturating_sub(1);
    let mut set = JoinSet::new();
    for (label, url) in candidates {
        let c = client.clone();
        set.spawn(async move {
            let r = fetch_release_one(&c, &url).await;
            (label, r)
        });
    }
    let mut errors: Vec<String> = Vec::new();
    let mut winner: Option<Value> = None;
    while let Some(joined) = set.join_next().await {
        match joined {
            Ok((_, Ok(v))) => { winner = Some(v); break; }
            Ok((label, Err(e))) => errors.push(format!("{label}：{e}")),
            Err(e) => errors.push(format!("检查任务异常：{}", brief(&e))),
        }
    }
    set.abort_all();
    if let Some(v) = winner { return Ok(v); }
    let detail: String = errors.join("；").chars().take(240).collect();
    Err(format!("检查更新失败（官方与 {mirror_count} 条加速线路均不可用：{detail}），请检查 NAS 网络或配置 FNCFD_UPDATE_MIRRORS"))
}

fn pick_asset(rel: &Value) -> Option<(String, String, u64)> {
    let assets = rel.get("assets")?.as_array()?;
    let a = assets.iter().find(|a| {
        a.get("name").and_then(|v| v.as_str()).map(|n| n.ends_with(".fpk")).unwrap_or(false)
    })?;
    let name = a.get("name")?.as_str()?.to_owned();
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)) { return None; }
    let url = a.get("browser_download_url")?.as_str()?.to_owned();
    if !url.starts_with("https://github.com/") { return None; }
    let size = a.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
    Some((name, url, size))
}

fn describe(rel: &Value, current: &str) -> Value {
    let tag = rel.get("tag_name").and_then(|v| v.as_str()).unwrap_or("").trim().to_owned();
    let version = tag.trim_start_matches('v').to_owned();
    let asset = pick_asset(rel);
    let notes_raw = rel.get("body").and_then(|v| v.as_str()).unwrap_or("");
    let notes: String = notes_raw.chars().take(3000).collect();
    json!({
        "current": current,
        "latest": version,
        "tag": tag,
        "hasUpdate": is_newer(&version, current),
        "url": rel.get("html_url").and_then(|v| v.as_str()).unwrap_or(""),
        "publishedAt": rel.get("published_at").and_then(|v| v.as_str()).unwrap_or(""),
        "notes": notes,
        "asset": asset.as_ref().map(|(name, url, size)| json!({"name": name, "url": url, "size": size})),
        "canDownload": asset.is_some(),
    })
}

/// Checks the latest GitHub Release against the running package version.
pub async fn check() -> Result<Value, String> {
    let client = client()?;
    let rel = fetch_release(&client).await?;
    let out = describe(&rel, crate::VERSION);
    if out.get("tag").and_then(|v| v.as_str()).unwrap_or("").is_empty() {
        return Err(String::from("最新 Release 缺少版本号"));
    }
    Ok(out)
}

fn candidates_with(official: &str, prefixes: &[String]) -> Vec<(String, String)> {
    let mut out = vec![(String::from("GitHub 官方"), official.to_owned())];
    for (i, prefix) in prefixes.iter().enumerate() {
        let p = prefix.trim_end_matches('/');
        if p.is_empty() { continue; }
        out.push((format!("加速线路 {}", i + 1), format!("{p}/{official}")));
    }
    out
}

fn build_candidates(official: &str) -> Vec<(String, String)> {
    let prefixes: Vec<String> = match std::env::var("FNCFD_UPDATE_MIRRORS") {
        Ok(v) if !v.trim().is_empty() => v.split(',').map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()).collect(),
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
    candidates_with(official, &prefixes)
}

pub fn validate_fpk(bytes: &[u8]) -> Result<(), String> {
    if bytes.len() < MIN_FPK_BYTES { return Err(format!("文件过小（{} 字节）", bytes.len())); }
    if bytes.len() < 2 || bytes[0] != 0x1f || bytes[1] != 0x8b { return Err(String::from("不是有效的 fpk（gzip 头不匹配）")); }
    let mut dec = GzDecoder::new(bytes);
    let mut head = [0u8; 64];
    let n = dec.read(&mut head).map_err(|e| format!("gzip 校验失败：{}", brief(&e)))?;
    if n < 16 { return Err(String::from("fpk 内容异常")); }
    Ok(())
}

async fn fetch_fpk(client: &reqwest::Client, url: &str) -> Result<bytes::Bytes, String> {
    let resp = tokio::time::timeout(Duration::from_secs(240), client.get(url).send())
        .await.map_err(|_| String::from("请求超时"))?
        .map_err(|e| format!("请求失败：{}", brief(&e)))?;
    let status = resp.status();
    if !status.is_success() { return Err(format!("HTTP {}", status.as_u16())); }
    let bytes = tokio::time::timeout(Duration::from_secs(240), resp.bytes())
        .await.map_err(|_| String::from("读取超时"))?
        .map_err(|e| format!("读取失败：{}", brief(&e)))?;
    validate_fpk(&bytes)?;
    Ok(bytes)
}

/// Downloads the newest `.fpk` into `<pkg_var>/updates/` for manual installation.
pub async fn download(st: &Arc<AppState>) -> Result<Value, String> {
    if st.app_update_busy.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        return Err(String::from("安装包正在下载中，请稍候"));
    }
    let res = download_inner(st).await;
    st.app_update_busy.store(false, Ordering::SeqCst);
    st.dirty("app-update");
    res
}

async fn download_inner(st: &Arc<AppState>) -> Result<Value, String> {
    let client = client()?;
    let rel = fetch_release(&client).await?;
    let tag = rel.get("tag_name").and_then(|v| v.as_str()).unwrap_or("").trim().to_owned();
    let version = tag.trim_start_matches('v').to_owned();
    if tag.is_empty() { return Err(String::from("最新 Release 缺少版本号")); }
    if !is_newer(&version, crate::VERSION) {
        return Ok(json!({"ok": true, "upToDate": true, "current": crate::VERSION, "latest": version}));
    }
    let (name, official, size) = pick_asset(&rel).ok_or_else(|| String::from("最新 Release 中没有可用的 fpk 安装包"))?;
    let dir = st.paths.pkg_var.join("updates");
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建更新目录失败：{}", brief(&e)))?;

    let mut set = JoinSet::new();
    for (label, url) in build_candidates(&official) {
        let c = client.clone();
        set.spawn(async move { let r = fetch_fpk(&c, &url).await; (label, r) });
    }
    let mut last_err = String::from("没有可用下载线路");
    let mut winner: Option<(String, bytes::Bytes)> = None;
    while let Some(joined) = set.join_next().await {
        match joined {
            Ok((label, Ok(bytes))) => { winner = Some((label, bytes)); break; }
            Ok((label, Err(e))) => { last_err = format!("{label}：{e}"); }
            Err(e) => { last_err = format!("下载任务异常：{}", brief(&e)); }
        }
    }
    set.abort_all();
    let (via, bytes) = winner.ok_or_else(|| format!("下载安装包失败（{last_err}）"))?;
    if size > 0 && bytes.len() as u64 != size {
        return Err(format!("安装包大小不一致：期望 {size} 字节，实际 {} 字节", bytes.len()));
    }

    let tmp = dir.join(format!(".{name}.part"));
    let dest = dir.join(&name);
    std::fs::write(&tmp, &bytes).map_err(|e| format!("写入安装包失败：{}", brief(&e)))?;
    std::fs::rename(&tmp, &dest).map_err(|e| { let _ = std::fs::remove_file(&tmp); format!("保存安装包失败：{}", brief(&e)) })?;
    for ent in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
        let p = ent.path();
        if p != dest && p.extension().and_then(|s| s.to_str()) == Some("fpk") { let _ = std::fs::remove_file(&p); }
    }
    st.app("INFO", &format!("应用安装包 {name} 已下载（{} MB，经 {via}），等待在飞牛应用中心手动安装", bytes.len() / 1_048_576));
    Ok(json!({
        "ok": true,
        "upToDate": false,
        "name": name,
        "version": version,
        "path": format!("{}", dest.display()),
        "size": bytes.len(),
        "via": via,
    }))
}

/// Returns the most recently downloaded `.fpk` for browser download.
pub fn latest_package(paths: &Paths) -> Result<(String, Vec<u8>), String> {
    let dir = paths.pkg_var.join("updates");
    let mut best: Option<(std::time::SystemTime, std::path::PathBuf)> = None;
    for ent in std::fs::read_dir(&dir).map_err(|_| String::from("尚未下载安装包"))?.flatten() {
        let p = ent.path();
        if p.extension().and_then(|s| s.to_str()) != Some("fpk") { continue; }
        let t = ent.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH);
        if best.as_ref().map(|(bt, _)| t > *bt).unwrap_or(true) { best = Some((t, p)); }
    }
    let p = best.map(|(_, p)| p).ok_or_else(|| String::from("尚未下载安装包"))?;
    let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("update.fpk").to_owned();
    if !name.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)) { return Err(String::from("安装包文件名异常")); }
    let bytes = std::fs::read(&p).map_err(|e| format!("读取安装包失败：{}", brief(&e)))?;
    Ok((name, bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_parse_and_compare() {
        assert_eq!(parse_ver("2027.102.1"), Some((2027, 1, 2, 1, 1)));
        assert_eq!(parse_ver("v2027.1102.12"), Some((2027, 11, 2, 1, 12)));
        assert_eq!(parse_ver("2027.1231.3"), Some((2027, 12, 31, 1, 3)));
        assert_eq!(parse_ver("2027.102.0"), None);
        assert_eq!(parse_ver("2027.132.1"), None);
        assert_eq!(parse_ver("2027.100.1"), None);
        assert_eq!(parse_ver("2.0.4"), None);
        assert_eq!(parse_ver("20270102.1"), Some((2027, 1, 2, 0, 1)));
        assert!(is_newer("2027.102.2", "2027.102.1"));
        assert!(!is_newer("2027.102.1", "2027.102.1"));
        assert!(!is_newer("2027.101.9", "2027.102.1"));
        assert!(is_newer("2027.103.1", "2027.102.9"));
        assert!(is_newer("2027.1102.1", "2027.102.9"));
        assert!(is_newer("2027.102.1", "20270102.9"));
        assert!(!is_newer("20270102.9", "2027.102.1"));
        assert!(is_newer("20270103.1", "2027.102.9"));
        assert!(!is_newer("garbage", "2027.102.1"));
    }

    #[test]
    fn picks_fpk_asset_only_from_github() {
        let rel = json!({
            "tag_name": "v2027.102.2",
            "assets": [
                {"name": "cloudflared-2027.102.2.fpk.sha256", "browser_download_url": "https://github.com/x/y/releases/download/v2027.102.2/cloudflared-2027.102.2.fpk.sha256", "size": 80},
                {"name": "cloudflared-2027.102.2.fpk", "browser_download_url": "https://github.com/x/y/releases/download/v2027.102.2/cloudflared-2027.102.2.fpk", "size": 22546460}
            ]
        });
        let (name, url, size) = pick_asset(&rel).expect("asset");
        assert_eq!(name, "cloudflared-2027.102.2.fpk");
        assert!(url.starts_with("https://github.com/"));
        assert_eq!(size, 22546460);
        let d = describe(&rel, "2027.102.1");
        assert_eq!(d["hasUpdate"], json!(true));
        assert_eq!(d["canDownload"], json!(true));
        let bad = json!({"tag_name": "v2027.102.2", "assets": [{"name": "../x.fpk", "browser_download_url": "https://github.com/x", "size": 1}]});
        assert!(pick_asset(&bad).is_none());
    }

    #[test]
    fn rejects_invalid_fpk_bytes() {
        assert!(validate_fpk(b"not a package").is_err());
        assert!(validate_fpk(&vec![0u8; MIN_FPK_BYTES + 1]).is_err());
    }

    #[test]
    fn release_metadata_candidates_include_official_and_mirrors() {
        let official = "https://api.github.com/repos/ybd156/Fnos-Cloudflare-Tunnel/releases/latest";
        let c = candidates_with(official, &["https://gh-proxy.com/".into(), "https://gh-proxy.org".into()]);
        assert_eq!(c.len(), 3);
        assert_eq!(c[0].0, "GitHub 官方");
        assert_eq!(c[0].1, official);
        assert_eq!(c[1].1, format!("https://gh-proxy.com/{official}"));
        assert_eq!(c[2].1, format!("https://gh-proxy.org/{official}"));
    }
}
