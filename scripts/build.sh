#!/usr/bin/env bash
#
# Build the Cloudflare Tunnel .fpk package for fnOS (Rust runtime).
#
#   ./scripts/build.sh                 release build + validations, then pack with fnpack
#   ./scripts/build.sh --no-pack       stop after validations (no fnpack needed)
#   ./scripts/build.sh --debug         faster unoptimised build (development)
#   ./scripts/build.sh --skip-fetch    do not download cloudflared when it is absent
#
# Requirements: Rust toolchain (cargo/rustc). For packing: the official `fnpack`
# utility (https://developer.fnnas.com/docs/cli/fnpack), or set FNPACK=/path/to/fnpack.
# `node` is optional and only used for `node --check` on the frontend bundle.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

NO_PACK=0
SKIP_FETCH=0
PROFILE=release
for arg in "$@"; do
    case "$arg" in
        --no-pack) NO_PACK=1 ;;
        --skip-fetch) SKIP_FETCH=1 ;;
        --debug) PROFILE=debug ;;
        -h|--help) sed -n '2,13p' "$0"; exit 0 ;;
        *) echo "ERROR: unknown option: $arg" >&2; exit 2 ;;
    esac
done

step() { printf '\n\033[1;36m==>\033[0m \033[1m%s\033[0m\n' "$*"; }
fail() { printf '\033[1;31mERROR:\033[0m %s\n' "$*" >&2; exit 1; }

# ------------------------------------------------------------- locate cargo
CARGO_BIN="${CARGO:-}"
if [ -z "$CARGO_BIN" ]; then
    if command -v cargo >/dev/null 2>&1; then
        CARGO_BIN="$(command -v cargo)"
    elif [ -x "$ROOT/.toolchain/rust/bin/cargo" ]; then
        CARGO_BIN="$ROOT/.toolchain/rust/bin/cargo"
    else
        fail "cargo not found in PATH (install Rust >= 1.80 or set CARGO=/path/to/cargo)"
    fi
fi
[ -x "$CARGO_BIN" ] || fail "not executable: $CARGO_BIN"

# --------------------------------------------------- pinned cloudflared
CF_VERSION="2026.12.2"
CF_ASSET="cloudflared-linux-amd64"
CF_SHA256="758796d8fdea3c095a6899865e50a7a80b99d12d63a6e0e881ac14dcb1da51c2"
CF_DEST="$ROOT/app/cloudflared/app/bin/cloudflared"

step "Building fncfd ($PROFILE)"
if [ "$PROFILE" = "release" ]; then
    (cd "$ROOT/server" && "$CARGO_BIN" build --release --locked)
    BUILT="$ROOT/server/target/release/fncfd"
else
    (cd "$ROOT/server" && "$CARGO_BIN" build --locked)
    BUILT="$ROOT/server/target/debug/fncfd"
fi
[ -x "$BUILT" ] || fail "build did not produce $BUILT"

step "Installing service binary into payload"
mkdir -p "$ROOT/app/cloudflared/app/bin"
install -m 0755 "$BUILT" "$ROOT/app/cloudflared/app/bin/fncfd"
"$ROOT/app/cloudflared/app/bin/fncfd" --version || fail "fncfd --version failed"

step "Validating frontend syntax"
if command -v node >/dev/null 2>&1; then
    node --check "$ROOT/app/cloudflared/app/www/app.js"
    echo "app.js: syntax OK"
else
    echo "node not found; skipping syntax check"
fi

step "Checking bundled cloudflared"
if [ ! -x "$CF_DEST" ]; then
    if [ "$SKIP_FETCH" = "1" ]; then
        echo "WARN: $CF_DEST missing and --skip-fetch was given; package would not include cloudflared"
    else
        URL="https://github.com/cloudflare/cloudflared/releases/download/${CF_VERSION}/${CF_ASSET}"
        echo "downloading cloudflared ${CF_VERSION} ..."
        TMP="$(mktemp "$ROOT/app/cloudflared/app/bin/.cloudflared.XXXXXX")"
        trap 'rm -f "$TMP"' EXIT
        curl -fL --retry 3 --connect-timeout 20 -o "$TMP" "$URL" || fail "download failed: $URL"
        GOT="$(sha256sum "$TMP" | awk '{print $1}')"
        [ "$GOT" = "$CF_SHA256" ] || fail "sha256 mismatch for cloudflared: got $GOT, expected $CF_SHA256"
        chmod 0755 "$TMP"
        mv -f "$TMP" "$CF_DEST"
        trap - EXIT
    fi
else
    GOT="$(sha256sum "$CF_DEST" | awk '{print $1}')"
    if [ "$GOT" != "$CF_SHA256" ]; then
        echo "WARN: bundled cloudflared sha256 differs from pin ($GOT)"
    else
        echo "cloudflared: pinned ${CF_VERSION} verified"
    fi
fi

step "Validating payload"
REQUIRED=(
    manifest ICON.PNG ICON_256.PNG ICON.svg
    config/privilege config/resource app/ui/config
    app/bin/fncfd app/www/index.html app/www/style.css app/www/app.js app/www/icon2.png
)
for f in "${REQUIRED[@]}"; do
    [ -f "$ROOT/app/cloudflared/$f" ] || fail "missing payload file: app/cloudflared/$f"
done
MANIFEST_VERSION="$(sed -n 's/^version = //p' "$ROOT/app/cloudflared/manifest" | head -n1)"
echo "$MANIFEST_VERSION" | grep -Eq '^[0-9]{4}\.[1-9][0-9]{2,3}\.[1-9][0-9]*$' || fail "manifest version must be YYYY.MDD.N (e.g. 2027.102.1): ${MANIFEST_VERSION:-<empty>}"
"$ROOT/app/cloudflared/app/bin/fncfd" --version | grep -Fq "fncfd ${MANIFEST_VERSION} " || fail "binary version does not match manifest ${MANIFEST_VERSION}"
echo "payload: ${#REQUIRED[@]} required files present (version ${MANIFEST_VERSION})"

if [ "$NO_PACK" = "1" ]; then
    step "Skipping fnpack (--no-pack)"
    exit 0
fi

step "Packing with fnpack"
[ -f "$CF_DEST" ] || fail "cannot pack: cloudflared binary is missing"
FNPACK_BIN="${FNPACK:-}"
if [ -z "$FNPACK_BIN" ]; then
    FNPACK_BIN="$(command -v fnpack || true)"
fi
[ -n "$FNPACK_BIN" ] && [ -x "$FNPACK_BIN" ] || fail "fnpack not found; install it or set FNPACK=/path/to/fnpack (see https://developer.fnnas.com/docs/cli/fnpack)"
# fnpack writes <app>.fpk into the current working directory (not next to -d).
# Collect it under dist/ so the CI and release steps have one stable location.
rm -f "$ROOT/cloudflared.fpk"
"$FNPACK_BIN" build -d "$ROOT/app/cloudflared"
mkdir -p "$ROOT/dist"
mv -f "$ROOT/cloudflared.fpk" "$ROOT/dist/cloudflared.fpk"
ls -lh "$ROOT/dist"/*.fpk
