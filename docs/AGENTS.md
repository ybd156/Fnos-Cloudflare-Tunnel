# AGENTS.md（2.0 · Rust）

先读 [`REFACTOR_PLAN.md`](REFACTOR_PLAN.md) 与 [`ARCHITECTURE.md`](ARCHITECTURE.md)。

## 目录

- `server/`：Rust 后端与 Cargo 工程（`src/`、`build.rs`、`Cargo.toml`、`Cargo.lock`）
- `app/cloudflared/`：fnOS 应用包（`manifest`、图标、`cmd/`、`app/ui/`、`app/www/` 前端）
- `scripts/`：`build.sh`、`test-lifecycle.sh`、`release.sh`
- `docs/`：架构、重构记录、本文件与截图

## 硬约束

1. **零运行时依赖**：服务只允许一个静态二进制 `fncfd`；不要引入需要系统动态库或外部解释器的能力。新增 crate 前先确认可 `--offline` 编译进 `Cargo.lock`。
2. **配置兼容**：`config.json` 的字段名、默认值、合并写语义不可变；`fncfd config-set` 必须只创建配置目录，不因无关目录不可写而失败。
3. **路径安全**：所有 `:id` 路径参数必须白名单校验（`[A-Za-z0-9_-]`），未知 id 的日志/停止/重启返回 404，不得创建运行时记录。
4. **Token 保密**：Token 只存服务端（0600），任何 API 只回掩码预览；日志中出现的 Token 必须脱敏为 `••••••`；只通过 `TUNNEL_TOKEN` 环境变量传给 cloudflared，不进命令行。
5. **Unix Socket**：监听 `$TRIM_APPDEST/app.sock`，路径长度受 AF_UNIX 108 字节限制；同时兼容 `GATEWAY_PREFIX` 前缀。
6. **单实例**：启动必须持有文件锁并写 `server.pid`；退出时清理 pid、socket 并回收 cloudflared 子进程。
7. **静态资源内嵌**：前端位于 `app/cloudflared/app/www/{index.html,style.css,app.js,icon2.png}`，修改后必须重新编译二进制；不得引入 CDN、远程字体或运行时构建。
8. **前端零依赖**：保持原生 JS/CSS；所有按钮通过事件委托 `data-action` 绑定；新增交互必须在桌面与 390px 移动端、浅色与深色下验证。
9. **打包**：`app/cloudflared/manifest` 的 `version` 采用 `YYYY.MDD.N`（年.月日.当天第 N 个包，例如 2027.102.1），`server/build.rs` 会把它注入 `fncfd --version` 与界面快照；`Cargo.toml` 仅保留内部 semver，不再要求与 manifest 相等。目录名必须等于 `appname = cloudflared`；`ICON.PNG`(64) / `ICON_256.PNG`(256) / `app/www/icon2.png`(64) 必须同步。
10. **cloudflared pin**：`scripts/build.sh` 中固定版本与 SHA-256，下载后必须校验；不得把二进制提交进仓库。
11. **图标**：源文件 `app/cloudflared/ICON.svg`（「双环」：深墨蓝底 + 极光青蓝环 + 暖象牙金环），需在 64/32/24px 下可辨；修改后重新导出三份 PNG。

## 常用命令（在仓库根目录执行）

```bash
(cd server && cargo build --release --locked)
(cd server && cargo test --locked)
./scripts/build.sh --no-pack --skip-fetch
setsid bash scripts/test-lifecycle.sh
```

## 坑

- `app/cloudflared/app/bin/fncfd` 是构建产物（gitignore），不提交。
- SSE 客户端必须处理服务端重启后的重连，并在 `visibilitychange` 恢复时强制校准一次快照。
- 设置保存提示「下次启动隧道时生效」：协议/区域/参数类设置不会热重启运行中的隧道。

## 发版规则（2027-01-02 起）

- 版本号格式 `YYYY.MDD.N`，例如 `2027.102.1`：年份 + 北京时间当天「月+日」（1 月 2 日记为 `102`，11 月 2 日记为 `1102`）+ 当天第几次发版 `N`（从 1 递增）。
- 每次发版 CI 打包发布 `.fpk` 后，会删除仓库内其余所有旧 Release 与标签，只保留当前最新版本。
- 发版统一用 `./scripts/release.sh "更新说明"`（先提交代码改动）：脚本自动计算当天序号、写入 manifest 的 version 与 changelog、提交、打 `v<版本>` 标签并推送，CI 负责打包与清理旧包。
- `fncfd --version` 与界面版本号由 `server/build.rs` 从 manifest 注入，不要手工改 `server/src/main.rs` 的版本字符串。
