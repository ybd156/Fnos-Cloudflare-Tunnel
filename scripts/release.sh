#!/usr/bin/env bash
# 按「年.月日.当天序号」发版：YYYY.MDD.N（如 2027.102.1 = 2027-01-02 当天第 1 次）
#   ./scripts/release.sh "本次更新说明（一行，可含 <br /> 等 changelog HTML）"
# 规则：
#   - 当天第一次发版 N=1；同一天再次发版 N 递增；
#   - 同一天的新包会由 CI 自动删除当天旧的 Release 与标签，只保留最新；
#   - 不同日期的版本全部保留。
# 运行前请先提交代码改动；本脚本只改 manifest、提交、打标签并推送 main 与标签。
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
[ $# -ge 1 ] && [ -n "$1" ] || { echo "用法: scripts/release.sh \"本次更新说明\"" >&2; exit 2; }
NOTE="$1"
if [ -n "$(git status --porcelain)" ]; then echo "ERROR: 工作区不干净，请先提交代码改动" >&2; exit 1; fi
TODAY="$(TZ=Asia/Shanghai date +%Y.%-m%d)"
CUR="$(sed -n 's/^version = //p' app/cloudflared/manifest | head -n1)"
PREFIX="${TODAY}."
if [[ "$CUR" == "$PREFIX"* ]] && [[ "${CUR#"$PREFIX"}" =~ ^[0-9]+$ ]]; then N=$(( ${CUR#"$PREFIX"} + 1 )); else N=1; fi
VER="${TODAY}.${N}"
python3 - "$VER" "$NOTE" <<'PY'
import sys
ver, note = sys.argv[1], sys.argv[2]
p='app/cloudflared/manifest'; s=open(p,encoding='utf-8').read()
import re
s2, n = re.subn(r'(?m)^version = .*$', 'version = '+ver, s, count=1)
assert n==1; s=s2
s2, n = re.subn(r'(?m)^changelog = ', 'changelog = '+ver+' '+note+'<br /><br />', s, count=1)
assert n==1; s=s2
open(p,'w',encoding='utf-8').write(s)
PY
git add app/cloudflared/manifest
git commit -q -m "release: ${VER}"
git tag -a "v${VER}" -m "v${VER}: ${NOTE}"
git push origin main
git push origin "v${VER}"
echo "released v${VER} (CI 将打包并清理当天旧 Release)"
