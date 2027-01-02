//! Stamp the fnOS package version (../app/cloudflared/manifest) into the binary.
//! Cargo.toml keeps an internal semver; the user-visible version follows
//! `YYYY.MDD.N` (year.month-day.Nth package built that day, e.g. 2027.102.1).
use std::{env, fs, path::Path};

fn main() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../app/cloudflared/manifest");
    println!("cargo:rerun-if-changed={}", manifest.display());
    let text = fs::read_to_string(&manifest).expect("read ../app/cloudflared/manifest");
    let version = text
        .lines()
        .find_map(|l| l.strip_prefix("version = "))
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .expect("version missing in ../app/cloudflared/manifest");
    println!("cargo:rustc-env=FNCFD_VERSION={version}");
}
