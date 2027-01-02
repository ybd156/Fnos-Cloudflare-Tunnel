//! fncfd — Cloudflare Tunnel for fnOS, Rust runtime.
mod account;
mod appupdate;
mod cloudflared;
mod config;
mod dns;
mod http;
mod logs;
mod paths;
mod state;
mod supervisor;
mod tunnels;

pub const VERSION: &str = env!("FNCFD_VERSION");

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("-v") | Some("version") => { println!("fncfd {VERSION} (rust)"); return; }
        Some("--help") | Some("-h") | Some("help") => {
            println!("fncfd {VERSION} — Cloudflare Tunnel for fnOS (Rust)\n\n用法:\n  fncfd                 启动服务（守护进程）\n  fncfd --version       显示版本\n  fncfd config-set      合并安装向导的 wizard_* 环境变量到 config.json");
            return;
        }
        Some("config-set") => {
            let p = paths::Paths::from_env();
            if let Some(parent) = p.config_file.parent() { let _ = std::fs::create_dir_all(parent); }
            match config::apply_wizard_settings(&p.config_file) {
                Ok(()) => { println!("配置已写入 {}", p.config_file.display()); return; }
                Err(e) => { eprintln!("写入配置文件 {} 失败：{e}", p.config_file.display()); std::process::exit(1); }
            }
        }
        Some(other) => { eprintln!("fncfd: 未知参数 {other}（使用 --help 查看用法）"); std::process::exit(2); }
        None => {}
    }
    let rt = match tokio::runtime::Builder::new_multi_thread().enable_all().worker_threads(2).max_blocking_threads(16).build() { Ok(r) => r, Err(e) => { eprintln!("无法初始化运行时：{e}"); std::process::exit(1); } };
    if let Err(e) = rt.block_on(daemon()) { eprintln!("fncfd: {e}"); std::process::exit(1); }
}

async fn daemon() -> Result<(), String> {
    let p = paths::Paths::from_env();
    p.ensure_dirs();
    let lock = paths::acquire_lock(&p.lock_file).map_err(|_| format!("fncfd 已在运行（无法获取 {}）", p.lock_file.display()))?;
    let pid = std::process::id();
    paths::atomic_write(&p.pid_file, format!("{pid}\n").as_bytes(), 0o644).map_err(|e| format!("写入 pid 文件失败：{e}"))?;
    paths::unlink_quiet(&p.socket_path);
    let listener = tokio::net::UnixListener::bind(&p.socket_path).map_err(|e| format!("无法监听 {}：{e}", p.socket_path.display()))?;
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&p.socket_path, std::fs::Permissions::from_mode(0o660));
    }
    let st = state::AppState::new(p.clone());
    st.app("INFO", &format!("fncfd {VERSION} (rust) 启动 · pid {pid} · socket {}", p.socket_path.display()));
    println!("fncfd {VERSION} listening on {}", p.socket_path.display());
    supervisor::auto_start(&st);

    let mut tasks = Vec::new();
    { let st = st.clone(); tasks.push(tokio::spawn(async move { http::run_unix(st, listener).await; })); }
    if p.tcp_port > 0 {
        let addr = format!("{}:{}", p.tcp_host, p.tcp_port);
        match tokio::net::TcpListener::bind(&addr).await {
            Ok(l) => { st.app("INFO", &format!("HTTP 监听 {addr}")); let st = st.clone(); tasks.push(tokio::spawn(async move { http::run_tcp(st, l).await; })); }
            Err(e) => st.app("WARN", &format!("TCP 监听 {addr} 失败：{e}（继续使用 Unix socket）")),
        }
    }

    let mut sigterm = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).map_err(|e| e.to_string())?;
    let mut sigint = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt()).map_err(|e| e.to_string())?;
    let mut sighup = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::hangup()).map_err(|e| e.to_string())?;
    loop {
        tokio::select! {
            _ = sigterm.recv() => break,
            _ = sigint.recv() => break,
            _ = sighup.recv() => { /* ignore terminal hangup: the service is started with nohup */ }
        }
    }
    st.app("INFO", "收到退出信号，正在停止隧道…");
    supervisor::shutdown_all(&st);
    tokio::time::sleep(std::time::Duration::from_millis(400)).await;
    for t in tasks { t.abort(); }
    paths::unlink_quiet(&p.socket_path);
    if std::fs::read_to_string(&p.pid_file).map(|s| s.trim() == pid.to_string()).unwrap_or(false) { paths::unlink_quiet(&p.pid_file); }
    drop(lock);
    st.app("INFO", "fncfd 已退出");
    Ok(())
}
