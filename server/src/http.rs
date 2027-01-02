//! HTTP server: hyper 1.x over Unix socket (fnOS gateway) and optional TCP, JSON API, SSE, embedded static UI.
use crate::state::AppState;
use bytes::Bytes;
use flate2::write::GzEncoder;
use flate2::Compression;
use http_body_util::{BodyExt, Full};
use hyper::body::{Frame, Incoming};
use hyper::header::{ACCEPT_ENCODING, CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE, ETAG, IF_NONE_MATCH};
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use std::convert::Infallible;
use std::io::Write;
use std::pin::Pin;
use std::sync::{Arc, OnceLock};
use std::task::{Context, Poll};
use tokio::sync::mpsc;

type Resp = Response<http_body_util::combinators::BoxBody<Bytes, Infallible>>;

fn full(status: StatusCode, ct: &str, body: impl Into<Bytes>) -> Resp {
    let mut r = Response::new(Full::new(body.into()).map_err(|never| match never {}).boxed());
    *r.status_mut() = status;
    r.headers_mut().insert(CONTENT_TYPE, ct.parse().unwrap());
    r
}
fn json(status: StatusCode, v: serde_json::Value) -> Resp {
    let mut r = full(status, "application/json; charset=utf-8", serde_json::to_vec(&v).unwrap_or_default());
    r.headers_mut().insert(CACHE_CONTROL, "no-store".parse().unwrap());
    r
}
fn ok(v: serde_json::Value) -> Resp { json(StatusCode::OK, v) }
fn err(status: StatusCode, msg: impl Into<String>) -> Resp { json(status, serde_json::json!({"error": msg.into()})) }

struct Asset { name: &'static str, ct: &'static str, data: &'static [u8], gz: OnceLock<Vec<u8>> }
static INDEX: Asset = Asset { name: "index.html", ct: "text/html; charset=utf-8", data: include_bytes!("../../app/cloudflared/app/www/index.html"), gz: OnceLock::new() };
static APP_JS: Asset = Asset { name: "app.js", ct: "text/javascript; charset=utf-8", data: include_bytes!("../../app/cloudflared/app/www/app.js"), gz: OnceLock::new() };
static STYLE: Asset = Asset { name: "style.css", ct: "text/css; charset=utf-8", data: include_bytes!("../../app/cloudflared/app/www/style.css"), gz: OnceLock::new() };
static ICON: Asset = Asset { name: "icon2.png", ct: "image/png", data: include_bytes!("../../app/cloudflared/app/www/icon2.png"), gz: OnceLock::new() };

fn asset_for(path: &str) -> Option<&'static Asset> {
    match path {
        "/" | "/index.html" => Some(&INDEX),
        "/app.js" => Some(&APP_JS),
        "/style.css" => Some(&STYLE),
        "/icon2.png" | "/icon.png" | "/favicon.ico" => Some(&ICON),
        _ => None,
    }
}

/// The SPA shell is rendered per request so that relative asset URLs resolve
/// under the fnOS gateway prefix (`/app/cloudflared`) as well as on a bare
/// port. `%%CF_BASE%%` is replaced with the prefix the request arrived under,
/// or an empty string when there is none.
fn render_index(base: &str) -> String {
    String::from_utf8_lossy(INDEX.data).replace("%%CF_BASE%%", base)
}

fn serve_index(base: &str) -> Resp {
    let html = render_index(base);
    let mut r = full(StatusCode::OK, INDEX.ct, html);
    r.headers_mut().insert(CACHE_CONTROL, "no-store".parse().unwrap());
    r
}

/// Returns the gateway prefix when `path` is exactly that prefix or a
/// sub-path of it. A sibling such as `/app/cloudflared2` must not match.
fn gateway_base<'p>(prefix: &'p str, path: &str) -> Option<&'p str> {
    if prefix.is_empty() { return None; }
    let rest = path.strip_prefix(prefix)?;
    if rest.is_empty() || rest.starts_with('/') { Some(prefix) } else { None }
}

fn serve_asset(a: &'static Asset, req: &Request<Incoming>) -> Resp {
    let etag = format!("\"{}-{}\"", a.name, a.data.len());
    if req.headers().get(IF_NONE_MATCH).and_then(|v| v.to_str().ok()) == Some(etag.as_str()) {
        let mut r = Response::new(Full::new(Bytes::new()).map_err(|never| match never {}).boxed());
        *r.status_mut() = StatusCode::NOT_MODIFIED;
        r.headers_mut().insert(ETAG, etag.parse().unwrap());
        return r;
    }
    let gzip = req.headers().get(ACCEPT_ENCODING).and_then(|v| v.to_str().ok()).map(|v| v.contains("gzip")).unwrap_or(false);
    let mut r = if gzip {
        let gz = a.gz.get_or_init(|| { let mut e = GzEncoder::new(Vec::new(), Compression::new(5)); let _ = e.write_all(a.data); e.finish().unwrap_or_default() });
        let mut r = full(StatusCode::OK, a.ct, gz.clone());
        r.headers_mut().insert(hyper::header::CONTENT_ENCODING, "gzip".parse().unwrap());
        r
    } else { full(StatusCode::OK, a.ct, a.data) };
    r.headers_mut().insert(ETAG, etag.parse().unwrap());
    r.headers_mut().insert(CACHE_CONTROL, if a.name == "index.html" { "no-cache" } else { "public, max-age=300, must-revalidate" }.parse().unwrap());
    r
}

struct RxBody { rx: mpsc::Receiver<Result<Frame<Bytes>, Infallible>> }
impl http_body::Body for RxBody {
    type Data = Bytes;
    type Error = Infallible;
    fn poll_frame(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> {
        self.rx.poll_recv(cx)
    }
}

async fn read_json(req: Request<Incoming>) -> Result<serde_json::Value, Resp> {
    if let Some(len) = req.headers().get(hyper::header::CONTENT_LENGTH).and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<usize>().ok()) {
        if len > crate::paths::MAX_BODY_BYTES { return Err(err(StatusCode::PAYLOAD_TOO_LARGE, "请求体过大")); }
    }
    let body = req.into_body().collect().await.map_err(|_| err(StatusCode::BAD_REQUEST, "无法读取请求体"))?.to_bytes();
    if body.len() > crate::paths::MAX_BODY_BYTES { return Err(err(StatusCode::PAYLOAD_TOO_LARGE, "请求体过大")); }
    if body.is_empty() { return Ok(serde_json::json!({})); }
    serde_json::from_slice(&body).map_err(|_| err(StatusCode::BAD_REQUEST, "请求体不是有效的 JSON"))
}

fn query_u64(q: &str, key: &str, default: u64) -> u64 {
    q.split('&').find_map(|kv| kv.strip_prefix(&format!("{key}=")).and_then(|v| v.parse::<u64>().ok())).unwrap_or(default)
}

fn sse(st: Arc<AppState>) -> Resp {
    let mut rx = st.tx.subscribe();
    let (tx, mrx) = mpsc::channel::<Result<Frame<Bytes>, Infallible>>(512);
    tokio::spawn(async move {
        if tx.send(Ok(Frame::data(Bytes::from_static(b": connected\n\n")))).await.is_err() { return; }
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(15));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                r = rx.recv() => match r {
                    Ok(msg) => { let frame = format!("data: {msg}\n\n"); if tx.send(Ok(Frame::data(Bytes::from(frame)))).await.is_err() { break; } }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => { if tx.send(Ok(Frame::data(Bytes::from_static(b"data: {\"type\":\"dirty\",\"scope\":\"all\"}\n\n")))).await.is_err() { break; } }
                    Err(_) => break,
                },
                _ = tick.tick() => { if tx.send(Ok(Frame::data(Bytes::from_static(b": ping\n\n")))).await.is_err() { break; } }
                _ = tx.closed() => break,
            }
        }
    });
    let mut r = Response::new(RxBody { rx: mrx }.boxed());
    r.headers_mut().insert(CONTENT_TYPE, "text/event-stream".parse().unwrap());
    r.headers_mut().insert(CACHE_CONTROL, "no-cache".parse().unwrap());
    r.headers_mut().insert("x-accel-buffering", "no".parse().unwrap());
    r
}

async fn handle(st: Arc<AppState>, req: Request<Incoming>) -> Result<Resp, Infallible> {
    let method = req.method().clone();
    let raw_path = req.uri().path().to_string();
    let query = req.uri().query().unwrap_or("").to_string();
    let mut path = raw_path.clone();
    let mut base = "";
    let prefix = st.paths.gateway_prefix.trim_end_matches('/');
    if let Some(found) = gateway_base(prefix, &path) {
        let rest = &path[found.len()..];
        path = if rest.is_empty() { "/".into() } else { rest.to_string() };
        base = found;
    }
    if !path.starts_with("/api/") {
        if method != Method::GET && method != Method::HEAD { return Ok(err(StatusCode::METHOD_NOT_ALLOWED, "方法不允许")); }
        if let Some(a) = asset_for(&path) {
            if a.name == "index.html" { return Ok(serve_index(base)); }
            return Ok(serve_asset(a, &req));
        }
        if path == "/healthz" { return Ok(ok(serde_json::json!({"ok": true}))); }
        return Ok(err(StatusCode::NOT_FOUND, "未找到"));
    }
    let segs: Vec<&str> = path.trim_start_matches("/api/").split('/').filter(|s| !s.is_empty()).collect();
    let resp = route(&st, &method, &segs, &query, req).await;
    Ok(resp.unwrap_or_else(|r| r))
}

async fn route(st: &Arc<AppState>, method: &Method, segs: &[&str], query: &str, req: Request<Incoming>) -> Result<Resp, Resp> {
    match (method, segs) {
        (&Method::GET, ["snapshot"]) => {
            let mut snap = st.snapshot();
            let bin = crate::cloudflared::binary_info(&st.paths).await;
            let up = (crate::paths::now_ms() - crate::paths::parse_iso_ms(&st.started_at).unwrap_or(0)).max(0) / 1000;
            snap["binary"] = serde_json::to_value(bin).unwrap_or(serde_json::Value::Null);
            snap["version"] = serde_json::json!(st.version);
            snap["startedAt"] = serde_json::json!(st.started_at);
            snap["uptimeSec"] = serde_json::json!(up);
            snap["rust"] = serde_json::json!(true);
            snap["binaryBusy"] = serde_json::json!(st.binary_busy.load(std::sync::atomic::Ordering::SeqCst));
            snap["gatewayPrefix"] = serde_json::json!(st.paths.gateway_prefix);
            snap["appUpdateBusy"] = serde_json::json!(st.app_update_busy.load(std::sync::atomic::Ordering::SeqCst));
            Ok(ok(snap))
        }
        (&Method::GET, ["meta"]) => {
            let bin = crate::cloudflared::binary_info(&st.paths).await;
            Ok(ok(serde_json::json!({"version": st.version, "rust": true, "startedAt": st.started_at, "pid": std::process::id(), "gatewayPrefix": st.paths.gateway_prefix, "binary": bin})))
        }
        (&Method::GET, ["events"]) => Ok(sse(st.clone())),
        (&Method::GET, ["settings"]) => Ok(ok(serde_json::to_value(st.settings()).unwrap_or_default())),
        (&Method::PUT, ["settings"]) => { let v = read_json(req).await?; crate::tunnels::update_settings(st, &v).map(|s| ok(serde_json::to_value(s).unwrap_or_default())).map_err(|e| err(StatusCode::BAD_REQUEST, e)) }
        (&Method::GET, ["tunnels"]) => { let snap = st.snapshot(); Ok(ok(snap.get("tunnels").cloned().unwrap_or(serde_json::json!([])))) }
        (&Method::POST, ["tunnels"]) => { let v = read_json(req).await?; crate::tunnels::create(st, &v).await.map(|t| { let rt = st.rt(&t.id); let s = st.settings(); json(StatusCode::CREATED, crate::state::tunnel_view(&s, &t, &rt)) }).map_err(|e| err(StatusCode::BAD_REQUEST, e)) }
        (&Method::GET, ["tunnels", id]) => { let t = st.tunnel(id).ok_or_else(|| err(StatusCode::NOT_FOUND, "隧道不存在"))?; Ok(ok(crate::state::tunnel_view(&st.settings(), &t, &st.rt(id)))) }
        (&Method::PUT, ["tunnels", id]) => { let v = read_json(req).await?; crate::tunnels::update(st, id, &v).await.map(|t| ok(crate::state::tunnel_view(&st.settings(), &t, &st.rt(&t.id)))).map_err(|e| err(if e == "隧道不存在" { StatusCode::NOT_FOUND } else { StatusCode::BAD_REQUEST }, e)) }
        (&Method::DELETE, ["tunnels", id]) => crate::tunnels::remove(st, id).await.map(|_| ok(serde_json::json!({"ok": true}))).map_err(|e| err(if e == "隧道不存在" { StatusCode::NOT_FOUND } else { StatusCode::BAD_REQUEST }, e)),
        (&Method::POST, ["tunnels", id, action]) => match *action {
            "start" => { crate::supervisor::start(st, id).map(|_| ok(serde_json::json!({"ok": true}))).map_err(|e| err(StatusCode::CONFLICT, e)) }
            "stop" => { crate::supervisor::stop(st, id).map(|_| ok(serde_json::json!({"ok": true}))).map_err(|e| err(StatusCode::CONFLICT, e)) }
            "restart" => { crate::supervisor::restart(st, id).await.map(|_| ok(serde_json::json!({"ok": true}))).map_err(|e| err(StatusCode::CONFLICT, e)) }
            "probe" => { let list = crate::dns::probe(st, id).await; let rt = st.rt(id); Ok(ok(serde_json::json!({"origins": list, "originsAt": rt.origins_at}))) }
            "dns-check" => { let r = crate::dns::check(st, id).await; Ok(ok(serde_json::to_value(r).unwrap_or_default())) }
            "dns-repair" => { let r = crate::dns::ensure(st, id).await; Ok(ok(serde_json::to_value(r).unwrap_or_default())) }
            _ => Err(err(StatusCode::NOT_FOUND, "未知操作")),
        },
        (&Method::GET, ["tunnels", id, "logs"]) => {
            if st.tunnel(id).is_none() { return Err(err(StatusCode::NOT_FOUND, "隧道不存在")); }
            let since = query_u64(query, "since", 0);
            let limit = query_u64(query, "limit", crate::paths::MAX_LOG_LINES as u64).min(2000) as usize;
            let ring = st.ring(id);
            let lines = ring.since(since, limit);
            Ok(ok(serde_json::json!({"lines": lines, "lastSeq": ring.last_seq(), "since": since})))
        }
        (&Method::GET, ["tunnels", id, "config"]) => crate::tunnels::config_preview(st, id).map(|txt| full(StatusCode::OK, "text/plain; charset=utf-8", txt)).map_err(|e| err(StatusCode::NOT_FOUND, e)),
        (&Method::GET, ["logs"]) => {
            let since = query_u64(query, "since", 0);
            let limit = query_u64(query, "limit", crate::paths::MAX_LOG_LINES as u64).min(2000) as usize;
            let lines = st.app_log.since(since, limit);
            Ok(ok(serde_json::json!({"lines": lines, "lastSeq": st.app_log.last_seq(), "since": since})))
        }
        (&Method::GET, ["account"]) => Ok(ok(st.snapshot().get("account").cloned().unwrap_or_default())),
        (&Method::POST, ["account", "login"]) => crate::account::start_login(st).map(ok).map_err(|e| err(StatusCode::CONFLICT, e)),
        (&Method::POST, ["account", "cancel"]) => { crate::account::cancel_login(st); Ok(ok(serde_json::json!({"ok": true}))) }
        (&Method::POST, ["account", "logout"]) => crate::account::logout(st).map(|_| ok(serde_json::json!({"ok": true}))).map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e)),
        (&Method::POST, ["account", "refresh"]) => crate::account::refresh_remote(st).await.map(|list| ok(serde_json::json!({"remote": list}))).map_err(|e| err(StatusCode::BAD_GATEWAY, e)),
        (&Method::POST, ["account", "delete"]) => { let v = read_json(req).await?; let name = v.get("name").and_then(|x| x.as_str()).unwrap_or(""); crate::account::delete_remote(st, name).await.map(|_| ok(serde_json::json!({"ok": true}))).map_err(|e| err(StatusCode::BAD_REQUEST, e)) }
        (&Method::POST, ["account", "import"]) => { let v = read_json(req).await?; let name = v.get("name").and_then(|x| x.as_str()).unwrap_or(""); crate::account::import_remote(st, name).await.map(|t| { let rt = st.rt(&t.id); json(StatusCode::CREATED, crate::state::tunnel_view(&st.settings(), &t, &rt)) }).map_err(|e| err(StatusCode::BAD_REQUEST, e)) }
        (&Method::POST, ["account", "netcheck"]) => { let c = crate::account::run_checks(st).await; Ok(ok(serde_json::json!({"checks": c}))) }
        (&Method::GET, ["binary"]) => { let bin = crate::cloudflared::binary_info(&st.paths).await; Ok(ok(serde_json::to_value(bin).unwrap_or_default())) }
        (&Method::POST, ["binary", "update"]) => crate::account::update_binary(st).await.map(ok).map_err(|e| err(StatusCode::BAD_GATEWAY, e)),
        (&Method::POST, ["binary", "reset"]) => crate::account::reset_binary(st).map(|_| ok(serde_json::json!({"ok": true}))).map_err(|e| err(StatusCode::INTERNAL_SERVER_ERROR, e)),
        (&Method::GET, ["app", "update"]) => crate::appupdate::check().await.map(ok).map_err(|e| err(StatusCode::BAD_GATEWAY, e)),
        (&Method::POST, ["app", "download"]) => crate::appupdate::download(st).await.map(ok).map_err(|e| err(StatusCode::BAD_GATEWAY, e)),
        (&Method::GET, ["app", "package"]) => {
            let (name, bytes) = crate::appupdate::latest_package(&st.paths).map_err(|e| err(StatusCode::NOT_FOUND, e))?;
            let mut r = full(StatusCode::OK, "application/octet-stream", bytes);
            if let Ok(v) = format!("attachment; filename=\"{name}\"").parse() { r.headers_mut().insert(CONTENT_DISPOSITION, v); }
            r.headers_mut().insert(CACHE_CONTROL, "no-store".parse().unwrap());
            Ok(r)
        }
        _ => Err(err(StatusCode::NOT_FOUND, "接口不存在")),
    }
}

async fn serve_conn<I>(st: Arc<AppState>, io: I) where I: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static {
    let svc = service_fn(move |req: Request<Incoming>| { let st = st.clone(); async move { handle(st, req).await } });
    let _ = hyper::server::conn::http1::Builder::new().keep_alive(true).serve_connection(TokioIo::new(io), svc).await;
}

pub async fn run_unix(st: Arc<AppState>, listener: tokio::net::UnixListener) {
    loop {
        match listener.accept().await {
            Ok((stream, _)) => { let st = st.clone(); tokio::spawn(async move { serve_conn(st, stream).await; }); }
            Err(e) => { st.app("WARN", &format!("accept 失败：{e}")); tokio::time::sleep(std::time::Duration::from_millis(50)).await; }
        }
    }
}

pub async fn run_tcp(st: Arc<AppState>, listener: tokio::net::TcpListener) {
    loop {
        match listener.accept().await {
            Ok((stream, _)) => { let _ = stream.set_nodelay(true); let st = st.clone(); tokio::spawn(async move { serve_conn(st, stream).await; }); }
            Err(e) => { st.app("WARN", &format!("accept 失败：{e}")); tokio::time::sleep(std::time::Duration::from_millis(50)).await; }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gateway_base_matches_only_prefix_boundaries() {
        assert_eq!(gateway_base("/app/cloudflared", "/app/cloudflared"), Some("/app/cloudflared"));
        assert_eq!(gateway_base("/app/cloudflared", "/app/cloudflared/style.css"), Some("/app/cloudflared"));
        assert_eq!(gateway_base("/app/cloudflared", "/app/cloudflared2/style.css"), None);
        assert_eq!(gateway_base("/app/cloudflared", "/app/style.css"), None);
        assert_eq!(gateway_base("", "/style.css"), None);
    }

    #[test]
    fn index_shell_anchors_relative_assets_under_gateway_prefix() {
        let template = String::from_utf8_lossy(INDEX.data);
        assert!(template.contains("<base href=\"%%CF_BASE%%/\">"), "index.html must keep the base placeholder");
        let prefixed = render_index("/app/cloudflared");
        assert!(prefixed.contains("<base href=\"/app/cloudflared/\">"));
        assert!(prefixed.contains("href=\"style.css\"") && prefixed.contains("src=\"app.js\""));
        assert!(!prefixed.contains("%%CF_BASE%%"));
        let bare = render_index("");
        assert!(bare.contains("<base href=\"/\">"));
        assert!(!bare.contains("%%CF_BASE%%"));
    }

    #[test]
    fn index_is_not_served_with_stale_etag_cache() {
        // The shell varies by gateway prefix, so it must never be long-cached.
        let resp = serve_index("/app/cloudflared");
        assert_eq!(resp.headers().get(CACHE_CONTROL).and_then(|v| v.to_str().ok()), Some("no-store"));
        assert!(resp.headers().get(ETAG).is_none());
    }
}
