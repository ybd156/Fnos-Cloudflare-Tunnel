# Fnos-Cloudflare-Tunnel 2.0 重构方案

> 目标：在保持 1.4.x 全部用户能力与配置兼容的前提下，把项目重做为**单二进制 Rust 后端 + 零依赖原生前端**，
> 并完成一轮可度量的性能优化。本文档同时是实施记录：列出的模块均已落地。

## 1. 现状问题（1.4.x）

| 层面 | 问题 |
| --- | --- |
| 运行时 | Go 静态二进制（约 7.8MB），构建链依赖 Go 1.22 + 一批自研 Go 工具（icons/fetchcf/fpk/lint…），前端构建又依赖 Node |
| 前端 | 单页 6 个 ES 模块 + 3 秒全量轮询；每次轮询比对整页 HTML 字符串；样式 2000+ 行无统一 token；移动端仅做了「能看」 |
| 后端 | REST 轮询驱动，无推送；每次快照全量序列化所有隧道、日志元数据；日志读取每次打开文件读尾部 |
| 交互 | 新建隧道是单个长表单，四种类型的字段全部堆在一起；错误提示靠浏览器/Toast，缺少字段级即时校验 |
| 图标 | 1.4.10 的「橙底 + 白云 + 横向箭头」在小尺寸下辨识度一般，且是通用云上传语义，与 NAS 项目关联弱 |

## 2. 目标与非目标

**目标**
- 一个静态二进制 `fncfd`（Rust），无任何运行时依赖；`config.json`、`cert.pem`、凭据文件、`TRIM_*` 环境变量、Unix Socket + `GATEWAY_PREFIX` 全部兼容。
- 前端零构建、零外部 CDN、零字体/图片请求：3 个静态资源（index.html / style.css / app.js）编译进二进制，启动即用。
- 重做信息架构与视觉：浅色/深色双主题、桌面侧栏 + 移动底部导航、两步式新建向导、详情抽屉、分组设置页。
- 性能：事件驱动替代定时全量轮询；静态资源预压缩 + ETag/304；DOM 增量更新；日志视图按需渲染。
- 图标重做：从项目语义出发——**双环**（两枚相扣的圆环代表 NAS 与 Cloudflare 边缘之间的加密通道）。

**非目标（本期不做）**
- 不改 cloudflared 的调用方式与隧道模型；不引入数据库；不引入前端框架/打包器。
- 不做多用户/权限系统（沿用 fnOS 网关的单用户模型）。

## 3. 后端重构（Rust）

```
src/
├── main.rs        入口：加载路径/配置 → 初始化状态 → 恢复运行态 → 监听 Unix Socket → 优雅关停
├── paths.rs       TRIM_* 环境变量 → 所有路径、资源上限、二进制选择（数据目录优先于内置）
├── config.rs      config.json 数据模型：Tunnel / Settings / Ingress，默认值与规范化
├── state.rs       AppState：配置、运行时记录、日志环形缓冲、广播通道、脏版本号
├── logs.rs        服务日志 + 每隧道日志：追加、轮转、有界尾部读取
├── cloudflared.rs 子进程调用：argv 构造、config.yml 生成、Token 解码、版本探测、二进制更新/回滚
├── supervisor.rs  每隧道监督：启动/停止/重启、指数退避、稳定运行重置、孤儿清理
├── tunnels.rs     隧道 CRUD、字段校验、与运行时同步
├── account.rs     账户登录流程、远端隧道列表、网络自检、cloudflared 更新
├── dns.rs         DoH + 系统解析器回退的 CNAME 检查、自动路由修复
└── http.rs        hyper 服务：路由、静态资源（gzip 预压缩 + ETag）、SSE、统一错误
```

关键设计：
- **并发**：`tokio` 多线程运行时；共享状态用 `RwLock`/`Mutex`，子进程表用独立锁，避免持锁 await。
- **推送**：新增 `GET /api/events` SSE；任何写操作/监督状态变化递增 `rev` 并广播，前端据此拉取快照。
- **快照**：`GET /api/snapshot` 返回 `rev`、`binary`、`version`、`startedAt`、`uptimeSec`、`gatewayPrefix` 等，前端一次请求拿到整页所需数据。
- **兼容**：`fncfd config-set` 子命令保留，读取 `wizard_*` 环境变量合并写回配置；`fncfd --version` 输出 `fncfd <date>.<n> (rust)`。
- **安全**：Token 只存服务端（0600），任何响应只给掩码预览；日志脱敏替换 Token 原文；请求体上限；路径参数白名单校验；静态目录穿越防护。

## 4. 前端重构

- **技术选择**：原生 HTML/CSS/ES2020，无框架、无构建。`app.js` 单文件由设计原型收敛而来（约 1540 行），`style.css` 用 CSS 变量驱动双主题。
- **信息架构**
  - 概览：状态胶囊筛选（全部 / 运行中 / 需关注 / 已停止）+ 隧道卡片（状态色条、类型徽标、公网入口、源站/延迟、操作）。
  - 新建向导：第 1 步选类型（Token / 快速 / 本地管理 / 自定义），第 2 步只渲染该类型字段，字段级校验、错误定位、底部固定操作栏。
  - 详情抽屉：公网入口、源站探测、DNS 路由、日志（级别筛选 + 搜索 + 跟随底部 + 复制）。
  - 设置：连接 / 日志与监控 / 运行行为 / cloudflared 程序 四张分组卡片；底部悬浮「有未保存的更改」操作条；保存后提示生效时机。
  - 账户与服务日志独立页面；移动端 <900px 切换为底部导航，弹窗全屏。
- **交互细节**：统一 Toast；弹窗 Esc 关闭、焦点循环、`aria-*`；`prefers-reduced-motion` 降级；主题记忆 localStorage。

## 5. 性能优化清单

| 项 | 1.4.x | 2.0 |
| --- | --- | --- |
| 状态更新 | 每 3s 全量快照 + 全量 DOM 比对 | SSE 事件驱动 + `rev` 去重；页面隐藏时暂停，恢复可见立即校准 |
| 静态资源 | 每文件每次读盘，无压缩 | 编译期 `include_bytes!` + 预 gzip，带 ETag/304，单次往返 |
| 日志 | 全量行拼进卡片 HTML，轮询重绘 | 独立日志视图，按级别/关键词筛选，仅渲染可见范围；SSE 追加增量 |
| 渲染 | 列表整块重建 | 按 key 增量更新 DOM，只更新变化的属性/文本 |
| 二进制 | Go ~7.8MB + 运行时依赖 | Rust release ~4.0MB（opt-level=s, LTO, strip, panic=abort），零依赖 |

## 6. 图标重做：「双环」

- **语义**：两枚相扣的圆环代表 NAS 与 Cloudflare 边缘之间的加密通道（Tunnel = 链接），交叠处发光；不画云、不画服务器、不画拱门或洞口。
- **配色**：深墨蓝底（#151F36 → #05070D）+ 极光青蓝渐变环（#5EE7FF → #4F8CFF → #9B6BFF）+ 暖象牙金环（#FFF1D6 → #FFC978 → #FF9F43）；冷色极光为主、暖金点缀，与旧橙色稿彻底区分。
- **工艺**：512 栅格矢量；两枚 44px 描边圆环相交，顶部高光弧线、柔和投影与外发光；在 64 / 32 / 24px 下仍保持清晰的相扣双环剪影。
- **源文件**：`app/cloudflared/ICON.svg`；产物 `ICON.PNG`(64)、`ICON_256.PNG`(256)、`app/www/icon.png`(64)。
- 早期试稿（橙底白云箭头、隧道拱门、云+NAS）均已废弃；设计过程保留在 `design/icon-shapes.html`。

## 7. 实施步骤（已完成）

1. 固化旧版契约：读 AGENTS/ARCHITECTURE/DESIGN、旧 Go 后端与生命周期脚本，列出必须兼容的路径、环境变量、HTTP 接口。
2. Rust 后端逐模块落地 → `cargo check` 通过 → 用假 cloudflared 跑真实生命周期（启动/停止/崩溃退避/重启/日志/设置持久化）。
3. 设计原型（`design/`）确定视觉与交互 → 生产化前端（真实 API/SSE/表单校验）→ Playwright 实测桌面/移动/深浅主题。
4. 新图标设计与落库；manifest 升至 2.0.0 并写 changelog；`build.sh` 改为 Cargo 构建 + 固定版本 cloudflared 校验 + fnpack 打包。
5. 清理旧 Go 工具与旧前端模块；更新文档。

## 8. 验证与验收

- `cargo build --release` 成功，产物 `app/cloudflared/app/bin/fncfd` 约 4.0MB，`--version` 正常。
- 生命周期套件：配置合并/持久化、隧道 CRUD、快速/Token 隧道启停、崩溃退避、重启、日志脱敏、SSE 推送全部通过。
- 浏览器实测：新建 Token/Quick 隧道、表单校验、设置保存与回滚、深色主题、390×844 移动端无横向溢出，控制台零错误。
- `./scripts/build.sh --no-pack` 通过；安装 fnpack 后可直接产出 `.fpk`。

## 9. 后续路线

- [x] Rust 单元测试：`cargo test --locked` 覆盖配置合并/脱敏/持久化、日志环形缓冲、YAML 渲染与参数拼装、隧道校验、DNS 目标解析、路径原子写与日志截断（27 个用例）。
- [ ] 用 Rust 重写 `scripts/test-lifecycle.sh` 为集成测试（当前保留 shell 套件）。
- [ ] 补充 SSE 断线重连的自动化用例与 100+ 隧道压力测试。
- [ ] 前端拆分为可缓存的长缓存资源（hash 文件名）+ 首屏内联关键 CSS。
- [ ] 图标提供 macOS/Windows 打包所需的多尺寸 ico/icns（如需）。

## 10. 2.0.1 修复记录

- `dns::host_port` 不再把 `http_status:` / `unix:` / `hello-world` / `bastion` 误当作网络地址。
- `tunnels::normalize_service` 支持裸 IPv6 `[::1]:9000/path` 自动补全协议。
- 清理全部 dead_code 告警，`cargo check` 零告警。
- `build.sh` 将 fnpack 输出从工作目录收集到 `dist/cloudflared.fpk`；CI 升级 `actions/checkout@v5`。

## 11. 2.0.2 修复记录

- **fnOS 桌面端空白页**：网关以 `/app/cloudflared`（无尾斜杠）打开时，`index.html` 的相对资源被解析到 `/app/style.css` 与 `/app/app.js` 而 404。现改为 `<base href="%%CF_BASE%%/">` 占位，由服务端按请求实际前缀注入（裸端口注入 `/`），并修正前缀边界匹配（`/app/cloudflared2` 不再误剥离）。
- **桌面窗口旧图标**：`app/cloudflared/app/ui/images/icon_64.png` 与 `icon_256.png` 仍是 1.4.x 橙色旧图标，已同步为「双环」新图标。
- 新增 3 个回归测试（`http::tests`），单元测试共 30 个。

## 12. 2.0.3 修复记录

- **旧版 cloudflared 抢跑**：`Paths::active_cf_bin` 改为比较内置与数据目录副本的版本，仅当副本严格更新时才使用；旧副本在设置页标为「已忽略旧副本」并可一键清理。新增 `version_of_sync` / `version_gt` 与缓存失效。
- **更新下载多线路加速**：先通过 GitHub API 查询最新版本，已是最新时约 1 秒返回、不再重复下载约 39MB；需要更新时 `account::update_candidates` 并发请求 GitHub 官方与 ghfast.top、gh-proxy.com、ghproxy.net、gh-proxy.org、hub.gitmirror.com、ghproxy.cc、mirror.ghproxy.com，最先通过 ELF/大小校验的线路胜出；`FNCFD_UPDATE_MIRRORS` 可覆盖线路列表；下载版本不高于内置时不安装。
- **桌面与浏览器图标缓存**：`ui/images/icon2_{64,256}.png`、`ui/config` 引用与 `www/icon2.png` favicon 改名，旧缓存路径不再命中旧橙色图标。
- 单元测试增至 33 个。

## 13. 2.0.4 修复记录

- **DNS 路由修复 1003**：`dns::ensure` 调用 `cloudflared tunnel route dns` 时补上 `--overwrite-dns`，主机名已存在 A / AAAA / CNAME 时不再报 “record with that host already exists”，自动覆盖为隧道 CNAME。新增 `route_dns_args` 与回归测试，单元测试共 34 个。

## 14. 发版规则调整（2027-01-02）

- 版本号采用 `YYYY.MDD.N`：年份 + 北京时间当天「月+两位日」（1 月 2 日 = `102`，11 月 2 日 = `1102`）+ 当天第 N 次修改。当天多次发版递增 N，并由 CI 删除当天旧的 Release/标签/资产，只保留当天最新包；不同日期全部保留。
- 兼容旧 `YYYYMMDD.N`：`appupdate` 同时解析两种格式，同一天内新格式始终高于旧格式，确保老版本能收到新格式更新。CI 清理时同时匹配当天的旧格式标签，避免迁移当天残留多个包。
- `build.rs` 读取 `app/cloudflared/manifest` 的 `version` 注入 `FNCFD_VERSION`，`fncfd --version` 与界面快照不再硬编码；`Cargo.toml` 保留内部 semver。
- 新增 `scripts/release.sh` 自动计算序号、写 manifest/changelog、提交、打标签并推送；`.github/workflows/build.yml` 新增同一天旧 Release 清理步骤。
- 2.0.3 / 2.0.4 两个同日旧 semver Release 迁移合并为 `20270102.1`，随后统一切换到 `2027.102.1`。

## 15. 应用更新（20270102.2）

- 飞牛不对第三方 fpk 开放应用内自升级接口，因此采用「应用内检查 + 下载 + 应用中心手动安装」流程，不尝试调用 `appcenter-cli`。
- 新增 `src/appupdate.rs`：`GET /api/app/update` 读取 GitHub 最新 Release，与当前 `YYYYMMDD.N` 版本比较并返回更新说明、发布时间、fpk 资产信息；`POST /api/app/download` 并发请求官方与多条加速线路下载 `.fpk`（校验 gzip 头、gzip 可解压、最小体积与 Release 声明大小），保存到 `<pkg_var>/updates/` 并清理同目录旧包；`GET /api/app/package` 以附件形式返回已下载的最新安装包供浏览器保存。
- 设置页新增「应用更新」卡片：显示当前版本、检查状态、最新版本、更新说明、发布页链接；有新版本时可下载安装包，完成后显示保存路径、浏览器下载入口与飞牛应用中心手动安装步骤。
- 前端仅在用户点击时发起检查/下载；下载期间服务端用 `app_update_busy` 防并发，完成后通过 SSE 刷新状态。新增 3 个单元测试，共 37 个。

## 16. 新建隧道向导重做（2027.102.1）

- **滚动结构**：`.modal` 改为纵向弹性布局，`.modal-head` / `.modal-foot` 固定，`.modal-body` 独立滚动；窄屏底部按钮始终可见，不再被长表单顶出视口。
- **文案与字段**：「隧道名称」改为「本机名称」，说明改为「仅在本机显示，用来区分不同隧道」；「关联的云端隧道」不再让用户二选一填写，改为分段控件「使用已有隧道 / 新建隧道」。
- **登录引导**：未登录时展示带图标的登录卡片与「前往登录」按钮；草稿保存在内存中，登录成功后（账户状态由 waiting 变为已登录）自动重新打开向导并恢复已填内容。
- **交互与可达性**：打开时自动聚焦首个字段；第 1 步按 Enter 进入下一步，第 2 步按 Enter 提交；校验失败自动滚动并聚焦首个错误字段；提交失败显示表单级错误横幅；提交中禁用按钮并展示加载状态；Esc 关闭脏表单前弹出确认；Tab 焦点限制在弹窗内。
- **视觉细节**：入站规则卡片聚焦高亮与品牌色序号、删除按钮弱化为图标按钮；规则计数胶囊；登录卡片、分段控件与错误横幅样式；`≤600px` 时规则网格单列、登录按钮换行、底部说明隐藏。
- 桌面 1440×900、800×630 与移动端 390×844 经 Playwright 实测无横向溢出、无控制台错误；截图已更新到 `docs/screenshots/`。

## 17. 仓库精简

- 删除未被任何文档或构建引用的 `FPK-SPEC.md`（1.x 调研期整理的 fnOS 规范副本）与过时的 `docs/DESIGN.md`（Node/Go 时代缺陷记录，内容已被 ARCHITECTURE / REFACTOR_PLAN 覆盖）。
- `scripts/test-lifecycle.sh` 删除已失效的 Go 编译分支与过期注释，直接使用 `build.sh` 产出的 `app/cloudflared/app/bin/fncfd`；按 Rust 运行时行为更新 5 处旧 Go 断言（`/api/snapshot`、`<base href>`、创建后由前端调用 start、`{"ok":true}` 响应）。
- 安全回归修复：Token 隧道改为通过 `TUNNEL_TOKEN` 环境变量传给 cloudflared，不再放进 argv（避免 `/proc/<pid>/cmdline` 泄露）；单测断言 argv 不含 token。
- 清理本地忽略产物：`target/`、`cloudflared/app/bin/`、`.toolchain/`（均由构建重新生成，不进入 Git）。
- 验证：`cargo test --offline` 37 passed；`scripts/test-lifecycle.sh` 55 passed / 0 failed。

## 18. 目录整理与 README 重写（2027-01-02）

- 构建、测试、发布脚本统一收进 `scripts/`：`build.sh`、`test-lifecycle.sh`、`release.sh`；根目录只保留工程配置、源码、应用包工程、文档与脚本目录。
- `scripts/build.sh` 的仓库根目录改为脚本所在目录的上一级，CI、AGENTS 与文档中的命令路径同步更新。
- 发布工作流改为：新版本 Release 发布成功后，删除仓库内其余所有旧 Release 与残留标签，只保留当前最新版本；同日本地旧标签一并清理。
- 重写根目录 `README.md`：功能矩阵、安装升级、版本规则、完整目录说明、构建/测试/发布命令与维护文档入口。

## 19. 根目录最终布局（2027-01-02）

- Rust 后端整体移入 `server/`：`Cargo.toml`、`Cargo.lock`、`build.rs`、`src/`；`build.rs` 改读 `../app/cloudflared/manifest`，`src/http.rs` 内嵌资源路径改 `../../app/cloudflared/app/www/...`。
- fnOS 应用包移入 `app/cloudflared/`（目录名仍等于 `appname`）；`AGENTS.md` 移入 `docs/AGENTS.md`。
- 根目录仅保留：`.github/`、`app/`、`docs/`、`scripts/`、`server/`、`README.md`（以及隐藏的 `.gitignore`、`.gitattributes`）。
- `scripts/build.sh`、`scripts/test-lifecycle.sh`、`scripts/release.sh`、`.github/workflows/build.yml`、`.gitignore`、`.gitattributes`、README、AGENTS、ARCHITECTURE 同步新路径；CI 中 cargo 命令改在 `server/` 下执行。
- 仅目录与构建路径调整，应用产物未变，不单独发版；推送 `main` 后 CI「测试」「打包 .fpk」均通过。

## 20. 应用更新检查走加速线路（2027-01-02）

- 问题：设置页「应用更新」的检查仅请求 `https://api.github.com/.../releases/latest`，NAS 无法直连 GitHub API 时直接报错；下载虽已并发走多条加速线路，检查却仍卡在官方 API。
- `server/src/appupdate.rs`：`fetch_release` 改为与下载一致的并发策略——官方 API 与所有加速前缀（gh-proxy.com、gh-proxy.org、ghfast.top、ghproxy.net、hub.gitmirror.com、ghproxy.cc、mirror.ghproxy.com，可用 `FNCFD_UPDATE_MIRRORS` 覆盖）同时请求同一 API 地址，首个返回合法版本 JSON 的线路胜出；全部失败时错误信息列出官方与加速线路均不可用，不再只提示确认访问 api.github.com。下载继续校验 gzip 头、文件大小。
- `server/src/account.rs`：`cloudflared` 更新的远端版本快路径同样改为官方 API 与镜像并发（5 秒超时），全部失败则直接进入多线路下载，不再在官方 API 上串行重试 9 秒。
- 前端设置页文案同步说明「检查与下载均走官方与多条加速线路并发」。
- 新增 `release_metadata_candidates_include_official_and_mirrors` 测试，共 38 个单元测试通过；本机实测 `/api/app/update` 返回 200（约 0.25 秒）。
- 发布 `2027.102.3`。
