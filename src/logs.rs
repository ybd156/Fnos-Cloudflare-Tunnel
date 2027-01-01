//! Bounded in-memory log ring with monotonic sequence numbers for cursor-based tailing.
use serde::Serialize;
use std::collections::VecDeque;
use std::sync::Mutex;

#[derive(Clone, Debug, Serialize)]
pub struct LogLine { pub seq: u64, pub ts: String, pub line: String }

pub struct Ring { inner: Mutex<Inner> }
struct Inner { buf: VecDeque<LogLine>, next: u64, cap: usize }

impl Ring {
    pub fn new(cap: usize) -> Self { Ring { inner: Mutex::new(Inner { buf: VecDeque::with_capacity(cap.min(4096)), next: 1, cap }) } }
    pub fn push(&self, line: &str) -> LogLine {
        let mut g = self.inner.lock().unwrap();
        let item = LogLine { seq: g.next, ts: crate::paths::now_iso(), line: line.trim_end_matches(['\r', '\n']).to_string() };
        g.next += 1;
        if g.buf.len() >= g.cap { g.buf.pop_front(); }
        g.buf.push_back(item.clone());
        item
    }
    pub fn seed_file(&self, path: &std::path::Path, max_bytes: u64, max_lines: usize) {
        for l in crate::paths::read_tail_lines(path, max_bytes, max_lines) { self.push(&l); }
    }
    /// Lines with seq > since; since == 0 means "last `limit` lines".
    pub fn since(&self, since: u64, limit: usize) -> Vec<LogLine> {
        let g = self.inner.lock().unwrap();
        if since == 0 {
            let start = g.buf.len().saturating_sub(limit);
            return g.buf.iter().skip(start).cloned().collect();
        }
        g.buf.iter().filter(|l| l.seq > since).take(limit.max(1)).cloned().collect()
    }
    pub fn last_seq(&self) -> u64 { let g = self.inner.lock().unwrap(); g.next - 1 }
    pub fn clear(&self) { let mut g = self.inner.lock().unwrap(); g.buf.clear(); g.next += 1; }
}
