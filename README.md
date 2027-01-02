# Cloudflare Tunnel for fnOS

[![build](https://github.com/ybd156/Fnos-Cloudflare-Tunnel/actions/workflows/build.yml/badge.svg)](https://github.com/ybd156/Fnos-Cloudflare-Tunnel/actions/workflows/build.yml)
[![release](https://img.shields.io/github/v/release/ybd156/Fnos-Cloudflare-Tunnel)](https://github.com/ybd156/Fnos-Cloudflare-Tunnel/releases/latest)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](Cargo.toml)

把 Cloudflare Tunnel 带到飞牛 OS（fnOS）的应用。内置官方 `cloudflared` 客户端，无需开放路由器端口，即可把 NAS 上的服务安全发布到公网并自动获得 HTTPS。

服务端是单个 Rust 二进制 `fncfd`（约 4 MB），前端是内嵌的原生 HTML/CSS/JS，**零运行时依赖**，不需要 Node.js、Go 或 Python。

## 功能特性

| 隧道类型 | 适用场景 | 需要 Cloudflare 账户 |
| --- | --- | --- |
| **Token 隧道** | 粘贴 Zero Trust 控制台生成的隧道 Token，配置由云端下发 | 是 |
| **快速隧道** | 一键获得 `*.trycloudflare.com` 临时公网地址 | 否 |
| **本地管理隧道** | 在应用内授权账户、创建隧道、配置 ingress 并自动添加 DNS 记录 | 是 |
| **自定义配置** | 直接使用已有的 `config.yml` | 视配置而定 |

- **新建向导**：两步完成；固定标题栏与底部操作栏，长表单独立滚动；自动聚焦、回车进入下一步/提交、校验失败定位到首个错误字段。
- **登录引导与草稿恢复**：未登录时显示登录卡片，登录成功后自动回到向导并保留已填写内容。
- **实时状态**：SSE 推送驱动界面刷新，页面隐藏时暂停、恢复可见立即校准；区分「隧道在线」与「源站可连」。
- **进程守护**：每个隧道独立 `cloudflared` 进程，异常退出按 5s → 60s 指数退避重启（最多 10 次，稳定 120s 重置）。
- **日志与运维**：一键启停/重启/编辑/删除，实时日志支持级别筛选、搜索、复制。
- **安全**：Token 只保存在服务端（`0600`），接口仅返回掩码预览；日志自动脱敏；Token 通过 `TUNNEL_TOKEN` 环境变量传递，不出现在命令行。
- **双主题与响应式**：浅色/深色主题，桌面侧栏 + 移动端底部导航。
- **组件更新**：可在应用内从 GitHub 更新 `cloudflared` 二进制（多线路加速下载、校验版本），也可一键恢复内置版本。
- **应用更新**：设置页检查新版本，多线路并发下载 `.fpk` 到数据目录，再到飞牛应用中心手动安装覆盖，配置与隧道保留。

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

应用图标「双环」：

<img src="cloudflared/ICON_256.PNG" alt="双环图标" width="128" />

## 安装与升级

1. 打开 [Releases](https://github.com/ybd156/Fnos-Cloudflare-Tunnel/releases/latest)，下载最新的 `cloudflared-<版本>.fpk`（可同时下载 `.sha256` 校验）。
2. 在飞牛 OS 应用中心选择手动安装 `.fpk`，安装完成后打开应用。
3. 按需创建隧道：
   - **Token**：从 Cloudflare Zero Trust 控制台复制 Token 粘贴即可；
   - **快速**：填写本地服务地址（如 `http://127.0.0.1:8080`）即可获得临时公网地址；
   - **本地管理**：先完成账户授权，再创建隧道并添加公共主机名与本地服务地址。

从 1.4.x 升级无需重新配置：`config.json` 字段、默认值与合并语义保持兼容，监听路径 `$TRIM_APPDEST/app.sock`、`GATEWAY_PREFIX` 反代前缀、生命周期脚本与 `fncfd config-set` 回调均未改变。

### 版本号与发布规则

- 版本格式为 `年.月日.当日序号`，例如 `2027.102.1` 表示 2027-01-02 当天第 1 次发布；同一天再次发布时序号递增。
- 每个正式版本对应标签 `v<版本>`；GitHub Actions 自动测试、构建并发布 `.fpk`。
- 每次发布只保留当前最新版本的 GitHub Release 与标签，旧版本会被自动清理。
- 应用内更新比较时兼容旧的 `YYYYMMDD.N` 格式，老版本可以平滑升级。

## 项目结构

```text
.
├── Cargo.toml / Cargo.lock       # Rust 工程配置与依赖锁定
├── build.rs                      # 构建脚本：从 manifest 注入版本号
├── src/                          # Rust 后端（单二进制 fncfd）
│   ├── main.rs                   # 入口：加载路径、加锁、监听 Unix Socket
│   ├── http.rs                   # HTTP/1.1 服务、静态资源、API 与 SSE
│   ├── supervisor.rs             # 隧道进程守护、重启退避、日志转发
│   ├── cloudflared.rs            # cloudflared 参数/配置生成与二进制版本
│   ├── tunnels.rs                # 隧道模型、校验与持久化
│   ├── account.rs                # Cloudflare 账户授权与二进制更新
│   ├── appupdate.rs              # 应用更新检查与 .fpk 下载
│   ├── dns.rs                    # 本地管理隧道的 DNS 路由修复
│   ├── config.rs                 # config.json 读写与合并
│   ├── state.rs                  # 运行时状态与事件广播
│   ├── logs.rs                   # 日志读取与脱敏辅助
│   └── paths.rs                  # fnOS 路径解析与文件工具
├── cloudflared/                  # fnOS 应用包工程（目录名必须等于 appname）
│   ├── manifest                  # 应用元信息、版本与 changelog
│   ├── ICON.svg / ICON.PNG / ICON_256.PNG
│   ├── app/www/                  # 前端源码：index.html / style.css / app.js / icon2.png
│   ├── app/ui/config             # 应用入口配置与桌面图标映射
│   ├── app/bin/                  # 构建产物 fncfd / cloudflared（不提交）
│   ├── cmd/                      # 生命周期脚本（含共用库 _lib）
│   ├── config/                   # privilege 与 resource 配置
│   └── wizard/                   # 安装 / 升级 / 卸载 / 设置向导
├── scripts/
│   ├── build.sh                  # Cargo 构建 → 校验载荷 → fnpack 打包
│   ├── test-lifecycle.sh         # 模拟安装生命周期测试（Linux）
│   └── release.sh                # 计算版本号、写 manifest/changelog、打标签推送
├── docs/
│   ├── ARCHITECTURE.md           # 2.0 架构与模块边界
│   ├── REFACTOR_PLAN.md          # 重构方案、验收记录与变更历史
│   └── screenshots/              # 界面截图
├── .github/workflows/build.yml   # CI：测试、打包、发布与旧版本清理
├── AGENTS.md                     # 维护约束与发版约定
└── README.md
```

`src/` 与 `cloudflared/app/www/` 会被编译进同一个 `fncfd` 二进制：前端资源通过 `include_str!` 内嵌，因此修改前端后必须重新构建，运行时不依赖外部静态目录。

## 构建

### 环境要求

- Rust stable（edition 2021）与 Cargo
- `node`（可选，仅用于 `node --check` 校验前端语法）
- `fnpack`（仅打包 `.fpk` 时需要，可用 `FNPACK=/path/to/fnpack` 指定）
- `curl`、`sha256sum`（首次下载并校验内置 `cloudflared`）

### 常用命令

```bash
./scripts/build.sh                 # release 构建 + 校验 + fnpack 打包 → dist/cloudflared.fpk
./scripts/build.sh --no-pack       # 只构建与校验（没有 fnpack 时使用）
./scripts/build.sh --debug         # 快速调试构建
./scripts/build.sh --skip-fetch    # 不自动下载缺失的 cloudflared（离线环境）
```

构建流程：`cargo build --release --locked` → 安装 `cloudflared/app/bin/fncfd` → `node --check`（如可用）→ 按固定版本与 SHA-256 校验/下载内置 `cloudflared` → 校验 12 项必需载荷 → `fnpack build -d cloudflared` → 产物收集到 `dist/cloudflared.fpk`。

### 测试

```bash
cargo test --locked                        # Rust 单元测试
setsid bash scripts/test-lifecycle.sh      # 生命周期集成测试（需要 Linux、curl、Unix Socket）
```

生命周期测试会模拟 fnOS 安装目录布局并驱动全部 `cloudflared/cmd/*` 脚本；运行前需先执行 `./scripts/build.sh --no-pack --skip-fetch` 生成 `cloudflared/app/bin/fncfd`。

### 发布

```bash
./scripts/release.sh "本次更新说明"   # 先提交代码改动，工作区必须干净
```

脚本会按北京时间计算当天序号、更新 `cloudflared/manifest` 的 `version` 与 `changelog`、提交并打 `v<版本>` 标签推送；CI 负责测试、打包、发布，并清理旧版本 Release 与标签。`fncfd --version` 与界面版本号由 `build.rs` 从 manifest 注入，不要手工修改。

## 维护文档

- [架构说明](docs/ARCHITECTURE.md)：运行形态、模块依赖与数据流。
- [重构与变更记录](docs/REFACTOR_PLAN.md)：2.0 重构方案、性能优化清单、验收与发版历史。
- [维护约定](AGENTS.md)：硬约束、前端规范、打包与发版规则。

## 许可

MIT
