# 架构（2.0 · Rust）

## 运行形态

- 单个可执行文件 `fncfd`（`app/cloudflared/app/bin/fncfd`，由 `scripts/build.sh` 从 `server/src/` 构建）。
- 启动：加载 `TRIM_*` 路径 → 读 `config.json` → 获取单实例文件锁并写 `server.pid` → 初始化日志 → 恢复上次运行/开机自启的隧道 → 监听 `$TRIM_APPDEST/app.sock`（Unix Socket，HTTP/1.1）。
- 网关把 `GATEWAY_PREFIX`（如 `/app/cloudflared`）前缀的请求反代到该 socket；服务同时兼容带前缀与不带前缀的路径。
- 每个隧道一个 `cloudflared` 子进程；服务退出时等待并清理子进程。

## 模块依赖（单向）

```
main → http → { tunnels, account, dns, logs, cloudflared, state, config, paths }
       supervisor → { cloudflared, logs, state, config, paths }
       tunnels / account / dns → cloudflared / config / state / paths
       state → config / paths / logs
```

| 模块（`server/src/`） | 职责 |
| --- | --- |
| `paths.rs` | `TRIM_*` 环境变量解析；数据目录、配置、日志、凭据、内置/已更新 cloudflared 的路径选择；资源上限 |
| `config.rs` | `Config { settings, tunnels }`、`Settings`、`Tunnel`、`Ingress` 模型；默认值、规范化、原子写与合并写 |
| `state.rs` | `AppState`：配置、每隧道运行时记录（状态/pid/重启次数/下次重启/公网地址/错误）、日志环形缓冲、SSE 广播、`rev` |
| `logs.rs` | 服务日志与每隧道日志的追加、轮转、尾部有界读取 |
| `cloudflared.rs` | argv/config.yml 生成、Token 解码、版本探测、更新与回滚、账户登录子进程 |
| `supervisor.rs` | 启动/停止/重启、崩溃退避（5s 起、×2、上限 60s、最多 10 次、稳定 120s 重置）、开机恢复 |
| `tunnels.rs` | 隧道创建/更新/删除校验；按类型（token/quick/local/config）规范化；与运行时同步 |
| `account.rs` | Cloudflare 登录状态机、远端隧道列表、网络自检（DNS/TCP） |
| `dns.rs` | DoH 查询 CNAME，失败回退系统解析器；`cloudflared tunnel route dns` 修复 |
| `http.rs` | 路由、JSON 响应、请求体上限、静态资源（编译期内嵌 + 预 gzip + ETag）、SSE、`/api/snapshot` 组装 |

## HTTP 接口（摘要）

- `GET /api/snapshot`：整页状态（settings、tunnels、account、binary、version、startedAt、uptimeSec、rev、gatewayPrefix）
- `GET /api/events`：SSE（`event: dirty` 携带新 rev）
- `POST /api/tunnels`、`PUT /api/tunnels/{id}`、`DELETE /api/tunnels/{id}`
- `POST /api/tunnels/{id}/start|stop|restart`
- `GET /api/tunnels/{id}/logs`、`POST /api/tunnels/{id}/dns/repair`
- `PUT /api/settings`
- `POST /api/account/login|logout|refresh`、`POST /api/account/update-binary|reset-binary`、`GET /api/diagnose`
- `GET /api/logs`（服务日志）
- 未知 `/api/*` 返回 404 JSON；`fncfd config-set` 为独立子命令。

## 前端

- `app/cloudflared/app/www/{index.html,style.css,app.js,icon2.png}`，无构建步骤，`include_bytes!` 编译进二进制。
- `index.html` 仅含壳结构与加载 app.js/style.css；`app.js` 内含轻量 hyperscript 渲染、状态归一化、SSE 客户端、向导表单校验、事件委托。
- 主题通过 `html[data-theme]` + CSS 变量切换，选择保存在 localStorage。

## 兼容契约

- `config.json` 字段、默认值、合并写语义与 1.4.x 相同。
- `TRIM_APPDEST`、`TRIM_PKG*`、`GATEWAY_PREFIX`、`TRIM_SERVICE_PORT` 等环境变量保持有效。
- 生命周期脚本 `app/cloudflared/cmd/*` 与向导文件不改；`fncfd --version`、`fncfd config-set` 输出契约保持。
- 打包目录名必须等于 `appname = cloudflared`。
