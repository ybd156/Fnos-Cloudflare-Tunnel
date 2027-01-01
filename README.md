# Cloudflare Tunnel for fnOS（飞牛 OS）

[![build](https://github.com/ybd156/Fnos-Cloudflare-Tunnel/actions/workflows/build.yml/badge.svg)](https://github.com/ybd156/Fnos-Cloudflare-Tunnel/actions/workflows/build.yml)

把 Cloudflare Tunnel（内网穿透）带到飞牛 OS 的应用。内置官方 `cloudflared`
客户端，在**不开放任何路由器端口**的前提下，把 NAS 上的服务安全发布到公网，
并自动获得 HTTPS 证书。

> **2.0.0 重构**：后端改为 Rust 单二进制、前端整体重做、性能优化、图标重绘。
> 完整方案与验收记录见 [`docs/REFACTOR_PLAN.md`](docs/REFACTOR_PLAN.md)，
> 界面样例见 [`docs/screenshots/`](docs/screenshots/)。

## 功能

| 隧道类型 | 说明 | 是否需要 Cloudflare 账户 |
| --- | --- | --- |
| **Token 隧道** | 粘贴 Zero Trust 控制台生成的隧道 Token，由云端远程下发配置，适合生产环境 | 需要 |
| **快速隧道** | 一键获得 `*.trycloudflare.com` 临时公网地址 | 不需要 |
| **本地管理隧道** | 在应用内完成账户授权、创建隧道、配置 ingress 路由并自动添加 DNS 记录 | 需要 |
| **自定义配置** | 直接使用您自己编写的 `config.yml` | 视配置而定 |

- **零运行时依赖**：服务是单个 Rust 静态二进制 `fncfd`（约 4MB），不需要 Node / Go / Python
- **两步式新建向导**：先选类型，再只填该类型需要的字段，字段级即时校验
- **实时推送**：SSE 事件流驱动界面刷新，页面隐藏时自动暂停，恢复可见立即校准
- **源站健康监测**：区分「隧道在线」与「源站可连」，Token 隧道从日志识别源站异常
- 每个隧道一个独立 `cloudflared` 进程；异常退出按指数退避自动重启（5s → 60s，最多 10 次，稳定 120s 重置）
- 单实例保护（内核级文件锁）；一键启停 / 重启 / 编辑 / 删除；实时日志（级别筛选、搜索、复制）
- Token 只保存在服务端（`0600`），响应仅返回掩码预览，日志中的 Token 自动脱敏
- 浅色 / 深色双主题，桌面侧栏 + 移动端底部导航
- 可从 GitHub 更新 `cloudflared` 二进制，并一键恢复内置版本
- 设置页可检查本应用新版本并并发加速下载 `.fpk`，保存到数据目录后在飞牛应用中心手动安装覆盖（配置与隧道保留）

## 界面

| 概览（浅色） | 概览（深色） |
| --- | --- |
| ![overview light](docs/screenshots/overview_light.png) | ![overview dark](docs/screenshots/overview_dark.png) |

| 新建向导 · 选择类型 | 新建向导 · 本地管理隧道 |
| --- | --- |
| ![wizard type](docs/screenshots/wizard_type.png) | ![wizard local](docs/screenshots/wizard_local.png) |

| 隧道详情 · 日志 | 设置 |
| --- | --- |
| ![detail](docs/screenshots/detail_token.png) | ![settings](docs/screenshots/settings.png) |

| 移动端概览 | 移动端向导 |
| --- | --- |
| ![mobile](docs/screenshots/mobile_overview.png) | ![mobile wizard](docs/screenshots/mobile_wizard_local.png) |

图标「双环」：

![icon](cloudflared/ICON_256.PNG)

## 目录结构

```
fnos-cloudflared/
├── Cargo.toml / Cargo.lock      # Rust 工程（tokio + hyper + reqwest + flate2）
├── src/                         # 后端：paths / config / state / logs / cloudflared /
│                                #       supervisor / tunnels / account / dns / http
├── cloudflared/                 # fnpack 工程目录（目录名必须等于 appname）
│   ├── manifest                 # 应用元信息（version 20270102.1，无 install_dep_apps）
│   ├── ICON.svg / ICON.PNG / ICON_256.PNG
│   ├── app/www/                 # index.html + style.css + app.js + icon.png（编译进二进制）
│   ├── app/ui/config            # 应用入口配置
│   ├── app/bin/fncfd            # 构建产物（不提交）
│   ├── cmd/                     # 生命周期脚本（含共用库 _lib）
│   ├── config/                  # privilege + resource
│   └── wizard/                  # 安装 / 升级 / 卸载 / 设置向导
├── tools/test-lifecycle.sh      # 模拟安装套件：用真实二进制跑生命周期脚本（Linux）
├── docs/
│   ├── REFACTOR_PLAN.md         # 2.0 重构方案、性能清单、图标说明、验收
│   ├── ARCHITECTURE.md          # 2.0 架构与模块边界
│   ├── DESIGN.md                # 1.x 缺陷与不变量历史记录
│   └── screenshots/             # 界面样例
└── build.sh                     # cargo 构建 → 校验载荷 → fnpack 打包
```

## 从 1.4.x 升级

- `config.json` 字段名、默认值、合并语义完全沿用；隧道、Token、账户凭据不需要重新配置。
- 仍监听 `TRIM_APPDEST/app.sock`，仍支持 `GATEWAY_PREFIX` 反向代理前缀，生命周期脚本与设置回调 `fncfd config-set` 不变。
- 仍然不需要 `nodejs_v24` 或任何其他依赖应用。

## 构建

需要 Rust（stable，edition 2021）与 cargo；打包还需要官方
[`fnpack`](https://developer.fnnas.com/docs/cli/fnpack)（或用 `FNPACK=/path/to/fnpack` 指定）。

```bash
./build.sh                 # release 构建 + 校验 + fnpack 打包 → dist/cloudflared.fpk
./build.sh --no-pack       # 只构建与校验（没有 fnpack 时用这个）
./build.sh --debug         # 快速调试构建
./build.sh --skip-fetch    # 不自动下载缺失的 cloudflared（离线环境）
```

`build.sh` 会：`cargo build --release --locked` → 安装 `cloudflared/app/bin/fncfd` →
`node --check` 校验前端语法（可选）→ 按固定版本与 SHA-256 校验/下载内置 `cloudflared` →
检查必需载荷 → `fnpack build -d cloudflared` → 将工作目录生成的 `cloudflared.fpk` 收集到 `dist/cloudflared.fpk`。

开发验证：

```bash
cargo test
setsid bash tools/test-lifecycle.sh   # 需要 Linux、curl、unix socket
```

## 许可

MIT
