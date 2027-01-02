//! Filesystem and process environment layout (all TRIM_* paths in one place).

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::io::AsRawFd;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_BODY_BYTES: usize = 1 << 20;
pub const MAX_APP_LOG_BYTES: u64 = 2 << 20;
pub const MAX_TUNNEL_LOG_BYTES: u64 = 1 << 20;
pub const MAX_TAIL_BYTES: u64 = 64 << 10;
pub const MAX_LOG_LINES: usize = 600;
pub const RESTART_BASE_MS: u64 = 5_000;
pub const RESTART_MAX_MS: u64 = 60_000;
pub const RESTART_MAX_ATTEMPTS: u32 = 10;
pub const RESTART_STABLE_MS: u64 = 120_000;

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct Paths {
    pub app_name: String,
    pub app_dest: PathBuf,
    pub pkg_var: PathBuf,
    pub pkg_tmp: PathBuf,
    pub pkg_etc: PathBuf,
    pub www: PathBuf,
    pub cf_bin: PathBuf,
    pub cf_bin_updated: PathBuf,
    pub server_bin: PathBuf,
    pub socket_path: PathBuf,
    pub gateway_prefix: String,
    pub cf_home: PathBuf,
    pub cf_dir: PathBuf,
    pub cert_file: PathBuf,
    pub tunnels_dir: PathBuf,
    pub logs_dir: PathBuf,
    pub config_file: PathBuf,
    pub app_log: PathBuf,
    pub cf_version_file: PathBuf,
    pub pid_file: PathBuf,
    pub lock_file: PathBuf,
    pub tcp_host: String,
    pub tcp_port: u16,
    active_bin_cache: Arc<Mutex<Option<PathBuf>>>,
}

fn env_or(key: &str, fallback: &str) -> String {
    std::env::var(key).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty()).unwrap_or_else(|| fallback.to_string())
}

impl Paths {
    pub fn from_env() -> Self {
        let name = env_or("TRIM_APPNAME", "cloudflared");
        let app_dest = PathBuf::from(env_or("TRIM_APPDEST", &format!("/var/apps/{name}/target")));
        let pkg_var = PathBuf::from(env_or("TRIM_PKGVAR", &format!("/var/apps/{name}/var")));
        let pkg_tmp = PathBuf::from(env_or("TRIM_PKGTMP", &format!("/var/apps/{name}/tmp")));
        let pkg_etc = PathBuf::from(env_or("TRIM_PKGETC", &format!("/var/apps/{name}/etc")));
        let tcp_port = std::env::var("TRIM_SERVICE_PORT").ok().and_then(|v| v.trim().parse::<u16>().ok()).unwrap_or(0);
        let gateway = env_or("GATEWAY_PREFIX", &format!("/app/{name}"));
        Self::build(name, app_dest, pkg_var, pkg_tmp, pkg_etc, tcp_port, gateway)
    }

    #[cfg(test)]
    pub fn rooted(root: &str) -> Self {
        let abs = PathBuf::from(root);
        Self::build("cloudflared".into(), abs.join("target"), abs.join("var"), abs.join("tmp"), abs.join("etc"), 0, "/app/cloudflared".into())
    }

    fn build(name: String, app_dest: PathBuf, pkg_var: PathBuf, pkg_tmp: PathBuf, pkg_etc: PathBuf, tcp_port: u16, gateway_prefix: String) -> Self {
        let cf_dir = pkg_var.join(".cloudflared");
        let cf_home = pkg_var.clone();
        Paths {
            www: app_dest.join("www"),
            cf_bin: app_dest.join("bin").join("cloudflared"),
            cf_bin_updated: pkg_var.join("bin").join("cloudflared"),
            server_bin: app_dest.join("bin").join("fncfd"),
            socket_path: app_dest.join("app.sock"),
            cert_file: cf_dir.join("cert.pem"),
            cf_version_file: pkg_var.join("cloudflared.version"),
            tunnels_dir: pkg_var.join("tunnels"),
            logs_dir: pkg_var.join("logs"),
            config_file: pkg_var.join("config.json"),
            app_log: pkg_var.join("server.log"),
            pid_file: pkg_var.join("server.pid"),
            lock_file: pkg_var.join("server.lock"),
            tcp_host: env_or("CF_TUNNEL_HOST", "127.0.0.1"),
            tcp_port,
            app_name: name,
            app_dest,
            pkg_var,
            pkg_tmp,
            pkg_etc,
            cf_home,
            cf_dir,
            gateway_prefix,
            active_bin_cache: Arc::new(Mutex::new(None)),
        }
    }

    pub fn ensure_dirs(&self) {
        for dir in [&self.pkg_var, &self.pkg_tmp, &self.cf_dir, &self.tunnels_dir, &self.logs_dir] {
            let _ = fs::create_dir_all(dir);
        }
    }

    pub fn active_cf_bin(&self) -> PathBuf {
        if let Some(p) = self.active_bin_cache.lock().ok().and_then(|g| g.clone()) { return p; }
        let chosen = self.resolve_active_cf_bin();
        if let Ok(mut g) = self.active_bin_cache.lock() { *g = Some(chosen.clone()); }
        chosen
    }

    /// Call after installing or removing the data-directory copy.
    pub fn invalidate_cf_bin_cache(&self) {
        if let Ok(mut g) = self.active_bin_cache.lock() { *g = None; }
    }

    /// Prefer the newer of the bundled binary and the data-directory copy.
    /// The data-directory copy is only used when it is strictly newer and
    /// runnable; a stale copy left by an older app version must not shadow
    /// the newer bundled cloudflared.
    fn resolve_active_cf_bin(&self) -> PathBuf {
        let updated_ok = self.cf_bin_updated.is_file();
        let builtin_ok = self.cf_bin.is_file();
        if !updated_ok { return self.cf_bin.clone(); }
        if !builtin_ok { return self.cf_bin_updated.clone(); }
        match (crate::cloudflared::version_of_sync(&self.cf_bin_updated), crate::cloudflared::version_of_sync(&self.cf_bin)) {
            (Some(u), Some(b)) if crate::cloudflared::version_gt(&u, &b) => self.cf_bin_updated.clone(),
            (Some(_), None) => self.cf_bin_updated.clone(),
            _ => self.cf_bin.clone(),
        }
    }

    pub fn tunnel_config(&self, id: &str) -> PathBuf {
        self.tunnels_dir.join(format!("{id}.yml"))
    }

    pub fn tunnel_log(&self, id: &str) -> PathBuf {
        self.logs_dir.join(format!("{id}.log"))
    }

    pub fn credential_file(&self, uuid: &str) -> PathBuf {
        self.cf_dir.join(format!("{uuid}.json"))
    }
}

static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Atomic write: temp file in the same directory, fsync, rename, chmod.
pub fn atomic_write(path: &Path, data: &[u8], mode: u32) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let n = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_file_name(format!(
        ".{}.{}.{}.tmp",
        path.file_name().and_then(|s| s.to_str()).unwrap_or("file"),
        std::process::id(),
        n
    ));
    let result = (|| -> io::Result<()> {
        let mut f = OpenOptions::new().write(true).create_new(true).mode(mode).open(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
        drop(f);
        let _ = fs::set_permissions(&tmp, std::os::unix::fs::PermissionsExt::from_mode(mode));
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

pub fn write_private(path: &Path, data: &[u8]) -> io::Result<()> {
    atomic_write(path, data, 0o600)
}

pub fn unlink_quiet(path: &Path) {
    let _ = fs::remove_file(path);
}

/// Read the last `max_bytes` of a file and return at most `max_lines` lines.
pub fn read_tail_lines(path: &Path, max_bytes: u64, max_lines: usize) -> Vec<String> {
    let Ok(mut f) = File::open(path) else { return Vec::new() };
    let Ok(meta) = f.metadata() else { return Vec::new() };
    if meta.is_dir() {
        return Vec::new();
    }
    let file_len = meta.len();
    let start = file_len.saturating_sub(max_bytes);
    let mut buf = vec![0u8; (file_len - start) as usize];
    if f.seek(SeekFrom::Start(start)).is_err() {
        return Vec::new();
    }
    let mut filled = 0usize;
    while filled < buf.len() {
        match f.read(&mut buf[filled..]) {
            Ok(0) => break,
            Ok(n) => filled += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return Vec::new(),
        }
    }
    buf.truncate(filled);
    let text = String::from_utf8_lossy(&buf).replace("\r\n", "\n");
    let mut lines: Vec<String> = text.split('\n').map(|s| s.to_string()).collect();
    if start > 0 && !lines.is_empty() {
        lines.remove(0);
    }
    if lines.last().map(|s| s.is_empty()).unwrap_or(false) {
        lines.pop();
    }
    if max_lines > 0 && lines.len() > max_lines {
        lines = lines.split_off(lines.len() - max_lines);
    }
    lines
}

/// Append one line to a private rotating file. Rotates to `<file>.1` first
/// when the file already reached `max_bytes`.
pub fn append_private(path: &Path, line: &str, max_bytes: u64) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    if let Ok(meta) = fs::metadata(path) {
        if max_bytes > 0 && meta.len() >= max_bytes {
            let backup = PathBuf::from(format!("{}.1", path.display()));
            let _ = fs::remove_file(&backup);
            let _ = fs::rename(path, &backup);
        }
    }
    let mut f = OpenOptions::new().create(true).append(true).mode(0o600).open(path)?;
    f.write_all(line.as_bytes())?;
    if !line.ends_with('\n') { f.write_all(b"\n")?; }
    Ok(())
}

/// Exclusive non-blocking flock guard held for the lifetime of the process.
pub struct LockGuard {
    _file: File,
}

pub fn acquire_lock(path: &Path) -> Result<LockGuard, io::Error> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file = OpenOptions::new().create(true).read(true).write(true).mode(0o600).open(path)?;
    let rc = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    if rc != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(LockGuard { _file: file })
}

pub fn now_iso() -> String {
    let d = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    format_iso(d.as_secs() as i64, d.subsec_millis())
}

pub fn now_hms() -> String {
    let d = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let secs = (d.as_secs() % 86400) as i64;
    format!("{:02}:{:02}:{:02}", secs / 3600, (secs % 3600) / 60, secs % 60)
}

/// Civil UTC date formatting from unix seconds (Howard Hinnant's algorithm).
pub fn format_iso(secs: i64, millis: u32) -> String {
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z", y, m, d, rem / 3600, (rem % 3600) / 60, rem % 60, millis)
}

/// Parse an RFC3339-ish ISO timestamp (as produced by now_iso) into unix millis.
pub fn parse_iso_ms(s: &str) -> Option<i64> {
    if s.len() < 19 {
        return None;
    }
    let y: i64 = s.get(0..4)?.parse().ok()?;
    let m: i64 = s.get(5..7)?.parse().ok()?;
    let d: i64 = s.get(8..10)?.parse().ok()?;
    let hh: i64 = s.get(11..13)?.parse().ok()?;
    let mm: i64 = s.get(14..16)?.parse().ok()?;
    let ss: i64 = s.get(17..19)?.parse().ok()?;
    let ms: i64 = s.get(20..23).and_then(|v| v.parse().ok()).unwrap_or(0);
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    Some((days * 86400 + hh * 3600 + mm * 60 + ss) * 1000 + ms)
}

pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as i64
}

/// Random lowercase hex string from /dev/urandom (time-based fallback).
pub fn random_hex(bytes: usize) -> String {
    let mut buf = vec![0u8; bytes];
    let ok = File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut buf)).is_ok();
    if !ok {
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as u64 ^ (std::process::id() as u64) << 32;
        for (i, b) in buf.iter_mut().enumerate() {
            *b = (seed.rotate_left((i * 7) as u32) & 0xff) as u8;
        }
    }
    buf.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmpdir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("fncfd-paths-{tag}-{}-{}", std::process::id(), now_ms()));
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn iso_format_and_parse_roundtrip() {
        for (secs, millis) in [(0i64, 0u32), (1_700_000_000, 123), (1_893_456_000, 999), (951_782_400, 1)] {
            let s = format_iso(secs, millis);
            assert_eq!(parse_iso_ms(&s), Some(secs * 1000 + millis as i64), "{s}");
        }
        assert_eq!(format_iso(0, 0), "1970-01-01T00:00:00.000Z");
        assert_eq!(parse_iso_ms("garbage"), None);
    }

    #[test]
    fn atomic_write_sets_mode_and_replaces() {
        use std::os::unix::fs::PermissionsExt;
        let d = tmpdir("atomic");
        let f = d.join("sub").join("cfg.json");
        atomic_write(&f, b"one", 0o600).unwrap();
        assert_eq!(fs::read(&f).unwrap(), b"one");
        assert_eq!(fs::metadata(&f).unwrap().permissions().mode() & 0o777, 0o600);
        atomic_write(&f, b"two", 0o600).unwrap();
        assert_eq!(fs::read(&f).unwrap(), b"two");
        let leftovers = fs::read_dir(f.parent().unwrap()).unwrap().filter_map(|e| e.ok()).count();
        assert_eq!(leftovers, 1);
        fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn append_private_adds_newline_and_rotates() {
        let d = tmpdir("append");
        let f = d.join("t.log");
        append_private(&f, "line1", 1024).unwrap();
        append_private(&f, "line2\n", 1024).unwrap();
        assert_eq!(fs::read_to_string(&f).unwrap(), "line1\nline2\n");
        append_private(&f, "line3", 8).unwrap();
        assert_eq!(fs::read_to_string(&f).unwrap(), "line3\n");
        assert_eq!(fs::read_to_string(d.join("t.log.1")).unwrap(), "line1\nline2\n");
        fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn read_tail_lines_handles_byte_and_line_limits() {
        let d = tmpdir("tail");
        let f = d.join("t.log");
        fs::write(&f, "a\nb\nc\nd\ne\n").unwrap();
        assert_eq!(read_tail_lines(&f, 1 << 20, 3), vec!["c", "d", "e"]);
        assert_eq!(read_tail_lines(&f, 1 << 20, 0), vec!["a", "b", "c", "d", "e"]);
        let tail = read_tail_lines(&f, 4, 10);
        assert_eq!(tail, vec!["e"]);
        assert!(read_tail_lines(&d.join("missing"), 1024, 10).is_empty());
        fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn rooted_layout_and_lock_guard() {
        let d = tmpdir("rooted");
        let p = Paths::rooted(&d.to_string_lossy());
        assert!(p.config_file.starts_with(&d));
        assert_eq!(p.active_cf_bin(), p.cf_bin);
        fs::create_dir_all(p.pkg_var.join("bin")).unwrap();
        fs::write(&p.cf_bin_updated, b"x").unwrap();
        p.invalidate_cf_bin_cache();
        assert_eq!(p.active_cf_bin(), p.cf_bin_updated);
        let lock = p.lock_file.clone();
        let g = acquire_lock(&lock).unwrap();
        assert!(acquire_lock(&lock).is_err());
        drop(g);
        assert!(acquire_lock(&lock).is_ok());
        assert_eq!(random_hex(8).len(), 16);
        fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn newer_binary_wins_between_bundled_and_data_copy() {
        use std::os::unix::fs::PermissionsExt;
        let d = tmpdir("binpick");
        let p = Paths::rooted(&d.to_string_lossy());
        fs::create_dir_all(p.cf_bin.parent().unwrap()).unwrap();
        fs::create_dir_all(p.cf_bin_updated.parent().unwrap()).unwrap();
        let script = |path: &Path, ver: &str| {
            fs::write(path, format!("#!/bin/sh\necho 'cloudflared version {ver} (built 2026-12-01)'\n")).unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
        };
        script(&p.cf_bin, "2026.12.2");
        script(&p.cf_bin_updated, "2026.10.5");
        p.invalidate_cf_bin_cache();
        assert_eq!(p.active_cf_bin(), p.cf_bin, "older data-dir copy must not shadow newer bundled binary");
        script(&p.cf_bin_updated, "2027.1.0");
        p.invalidate_cf_bin_cache();
        assert_eq!(p.active_cf_bin(), p.cf_bin_updated, "newer data-dir copy must be preferred");
        script(&p.cf_bin_updated, "2026.12.2");
        p.invalidate_cf_bin_cache();
        assert_eq!(p.active_cf_bin(), p.cf_bin, "equal versions prefer the bundled binary");
        fs::remove_dir_all(&d).ok();
    }
}
