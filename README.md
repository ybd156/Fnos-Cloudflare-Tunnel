# Cloudflare Tunnel for fnOS

[![build](https://github.com/ybd156/Fnos-Cloudflare-Tunnel/actions/workflows/build.yml/badge.svg)](https://github.com/ybd156/Fnos-Cloudflare-Tunnel/actions/workflows/build.yml)
[![release](https://img.shields.io/github/v/release/ybd156/Fnos-Cloudflare-Tunnel)](https://github.com/ybd156/Fnos-Cloudflare-Tunnel/releases/latest)

把 Cloudflare Tunnel 带到飞牛 OS（fnOS）：不开放路由器端口，把 NAS 服务安全发布到公网并自动获得 HTTPS。

服务端是单个 Rust 二进制 `fncfd`（约 4 MB），前端原生 HTML/CSS/JS 内嵌其中，零运行时依赖。

## 功能

- **四种隧道**：Token、快速隧道（`*.trycloudflare.com`）、本地管理隧道（应用内授权、创建隧道、配置 ingress、自动 DNS）、自定义 `config.yml`
- **新建向导**：两步完成，固定标题栏/底栏、表单独立滚动、自动聚焦、回车提交、错误定位、登录引导与草稿恢复
- **运行守护**：每个隧道独立 `cloudflared` 进程，异常退出指数退避重启；SSE 实时刷新，区分隧道在线与源站可连
- **安全**：Token 仅存服务端（`0600`），接口只回掩码，日志自动脱敏，通过 `TUNNEL_TOKEN` 环境变量传递，不进命令行
- **运维**：启停/重启/编辑/删除、实时日志筛选与搜索、浅色/深色主题、桌面与移动端适配
- **更新**：应用内更新 `cloudflared` 二进制（多线路下载、可恢复内置版本）；设置页检查并下载新版 `.fpk`

| 概览 | 新建向导 |
| --- | --- |
| ![overview](docs/screenshots/overview_light.png) | ![wizard](docs/screenshots/wizard_local.png) |

更多截图见 [`docs/screenshots/`](docs/screenshots/)。

## 安装

1. 从 [Releases](https://github.com/ybd156/Fnos-Cloudflare-Tunnel/releases/latest) 下载最新的 `cloudflared-<版本>.fpk`（可选 `.sha256` 校验）。
2. 在飞牛 OS 应用中心手动安装，打开应用后按向导创建隧道。

从 1.4.x 升级保留原有 `config.json`、隧道与账户凭据。

## 版本规则

- 格式 `年.月日.当日序号`，如 `2027.102.2`；同日多次发布序号递增。
- 每次发布由 CI 测试、打包并发布 `.fpk`，随后清理全部旧 Release 与标签，只保留最新版本。

## 开发

需要 Rust stable；打包需要 [`fnpack`](https://developer.fnnas.com/docs/cli/fnpack)（`FNPACK=/path/to/fnpack` 可指定）；`node` 可选。

```bash
./scripts/build.sh                 # release 构建 + 校验 + 打包 → dist/cloudflared.fpk
./scripts/build.sh --no-pack       # 只构建与校验
(cd server && cargo test --locked) # 单元测试
setsid bash scripts/test-lifecycle.sh   # 生命周期测试（需先构建）
./scripts/release.sh "更新说明"     # 发版（工作区需干净）
```

## 目录

```text
├── server/              # Rust 后端（Cargo 工程：src、build.rs、Cargo.toml/lock）
├── app/cloudflared/     # fnOS 应用包：manifest、图标、cmd/、app/ui、app/www 前端
├── scripts/             # build.sh / test-lifecycle.sh / release.sh
├── docs/                # ARCHITECTURE.md / REFACTOR_PLAN.md / AGENTS.md / screenshots
└── README.md
```

修改 `server/src/` 或 `app/cloudflared/app/www/` 后必须重新构建（前端资源编译进二进制）。

## 文档

- [架构说明](docs/ARCHITECTURE.md)
- [重构与变更记录](docs/REFACTOR_PLAN.md)
- [维护约定](docs/AGENTS.md)

## 许可

MIT
