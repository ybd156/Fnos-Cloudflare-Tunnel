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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_assigns_monotonic_sequence_and_trims() {
        let r = Ring::new(3);
        assert_eq!(r.push("a").seq, 1);
        assert_eq!(r.push("b\n").line, "b");
        r.push("c");
        let last = r.push("d");
        assert_eq!(last.seq, 4);
        assert_eq!(r.last_seq(), 4);
        let tail: Vec<String> = r.since(0, 10).into_iter().map(|l| l.line).collect();
        assert_eq!(tail, vec!["b", "c", "d"]);
        assert_eq!(r.since(0, 2).len(), 2);
        assert_eq!(r.since(0, 2)[0].seq, 3);
    }

    #[test]
    fn ring_since_returns_only_newer_lines() {
        let r = Ring::new(10);
        for i in 0..5 { r.push(&format!("l{i}")); }
        let newer: Vec<u64> = r.since(3, 10).into_iter().map(|l| l.seq).collect();
        assert_eq!(newer, vec![4, 5]);
        assert!(r.since(5, 10).is_empty());
        assert_eq!(r.since(0, 1)[0].line, "l4");
    }
}
