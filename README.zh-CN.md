<div align="center">

[English](README.md) · **简体中文** · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [Français](README.fr.md)

<a href="https://wnzai.github.io/magpie-rust/?lang=zh-CN">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/mark-dark.svg" />
  <img src="assets/brand/mark.svg" width="88" height="88" alt="Magpie-Rust" />
</picture>
</a>

<h1>Magpie-Rust</h1>

**给 API Key 用户的 6.7 MiB 安全带。**

<a href="https://wnzai.github.io/magpie-rust/?lang=zh-CN">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
  <img src="assets/banner-light.svg" width="100%" alt="Magpie-Rust — 给 API Key 用户的 6.7 MiB 安全带：体积小 17 倍、4.6 MiB 内存、+61 µs 延迟、429 自动换号与手机一键急停" />
</picture>
</a>

### **凌晨 2 点 Claude Code 撞上 `429` 卡死，或者 Agent 死循环一夜烧干你的 API 账单。**

**Magpie-Rust 是给 API Key 用户的 `6.7 MiB` 纯 Rust 安全带**（**体积小 17 倍**、`4.6 MiB` 空闲内存、`+61 µs` p50）。运行 `magpie-rust setup` 即可接管 Claude Code / Codex / OpenCode / Gemini CLI，获得 `429`、`usage` 与 `pace` 路由、内存级隐私脱敏、费用统计、`5xx` 防重复计费与手机一键急停。

[![Stars](https://img.shields.io/github/stars/wnzai/magpie-rust?style=flat-square&color=2563EB&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust) [![Release](https://img.shields.io/github/v/release/wnzai/magpie-rust?style=flat-square&color=0B0B0E&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/releases/tag/v0.12.6) [![Downloads](https://img.shields.io/github/downloads/wnzai/magpie-rust/total?style=flat-square&color=0B0B0E&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/releases) [![Binary](https://img.shields.io/badge/binary-6.7%20MiB-2563EB?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.12.3.md) [![Idle RAM](https://img.shields.io/badge/idle%20RAM-4.6%20MiB-0B0B0E?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.5.0.md#local-verification) [![p50 Overhead](https://img.shields.io/badge/p50-+61%20%C2%B5s-10B981?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.5.0.md#local-verification) [![License MIT](https://img.shields.io/badge/license-MIT-0B0B0E?style=flat-square&labelColor=F8FAFC)](LICENSE) [![CI](https://img.shields.io/github/actions/workflow/status/wnzai/magpie-rust/ci.yml?branch=main&style=flat-square&label=CI&color=2563EB&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/actions/workflows/ci.yml)

**[🌐 官网](https://wnzai.github.io/magpie-rust/?lang=zh-CN)** · **[🕹️ 在线交互演示](https://wnzai.github.io/magpie-rust/?lang=zh-CN#live-demo)** · **[⬇️ macOS](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-desktop-macos-arm64.dmg)** · **[⬇️ Windows](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-desktop-windows-x64.msi)** · **[⬇️ Linux](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-desktop-linux-x64.AppImage)** · **[⬇️ Android](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-android-v0.12.6-vc40-release.apk)** · **[⭐ 点个 Star](https://github.com/wnzai/magpie-rust)**

**[免安装体验](https://wnzai.github.io/magpie-rust/#live-demo) · [首次使用与系统拦截说明](docs/first-run.md#中文)**<br>
macOS 未公证，Windows 未签名。受管设备可能禁止运行。

```sh
brew install wnzai/tap/magpie-rust
# 或：curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.6/scripts/install.sh | sh -s -- v0.12.6
```

```sh
magpie-rust setup          # interactive wizard (provider, agent, up, smoke test)
magpie-rust import-magpie  # one-click migrate providers, key pools & quotaGroups
magpie-rust privacy on     # optional in-memory secret redaction
magpie-rust quota          # tokens, USD cost, live upstream quotaGroups & failovers
```

<a href="https://wnzai.github.io/magpie-rust/?lang=zh-CN#live-demo">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/demo-dark.gif" />
  <img src="docs/screenshots/demo-light.gif" width="900" alt="Magpie-Rust 交互舞台（模拟）：Agent 绑定 provider/model、路由组 429 自动切换、Profile 切换、配额条、死循环拦截与手机 PAUSE 熔断键。" />
</picture>
</a>

<sub>官网交互舞台的模拟演示（不连接本机，无真实付费调用）— <a href="https://wnzai.github.io/magpie-rust/?lang=zh-CN#live-demo">点击在浏览器中亲自体验「模拟 429 换号」与「手机 PAUSE 急停」 ↗</a></sub>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/showcase-dark.svg" />
  <img src="assets/showcase-light.svg" alt="Agent → 127.0.0.1:8787 上的 magpie-rust → Provider 池（429 自动切换路由组、OpenAI ↔ Anthropic 桥接、手机熔断）。" width="960" />
</picture>

</div>

### 为什么选 Magpie-Rust

| 对比维度 | 🦀 **Magpie-Rust（`v0.12.6`）** | 🐦 **[Magpie](https://github.com/yetone/magpie)（`v0.1.7254`）** | 😵 **直连上游 / 手管 Key** |
| :--- | :--- | :--- | :--- |
| **订阅登录（ChatGPT Pro / Claude Max）** | `auth import` + 订阅透传（同一 Agent 自己的订阅照常用，叠加安全带与 `429` 换 Key；出于服务条款不做跨 Agent 共享） | ✅ 跨 Agent 共享订阅 | ❌ |
| **CLI 单二进制（macOS arm64）** | **`6.7 MiB`** 纯 Rust（**缩小 17 倍**） | `111.1 MiB` Go 二进制 | — |
| **桌面安装包（macOS）** | **`6.1 MiB`** Tauri 2 DMG（**缩小 7.4 倍**） | `44.5 MiB` DMG | — |
| **空闲 / 压测后内存** | **`4.6 MiB`** 空闲 · **`5.6 MiB`** 压测后 | Go 运行时 + GUI 壳 | — |
| **网关附加 p50 延迟** | **`+61 µs`** JSON · **`+91 µs`** SSE（Apple M5） | 本地 Go 代理一跳 | `0 µs` |
| **对齐 Magpie 的命令写法** | ✅ `claude`/`codex`/`opencode`/`gemini`、`group`、`save`/`use`、`quota` | ✅ 原生支持 | ❌ 手改多份配置 |
| **真实 Claude Code & Codex 0.179.0** | ✅ [`tests/clients.rs`](tests/clients.rs) 实测回放通过 | ✅ 原生支持 | 仅限原生协议 |
| **`429` 自动换号与跨协议桥接** | ✅ 自动跳转 + fail-closed OpenAI ↔ Anthropic 桥接 | ✅ 内置 | ❌ 触发 429 直接停摆 |
| **`5xx` 防重复计费保护** | ✅ 默认安全（需 `Idempotency-Key` 或 `--failover-on-5xx`） | 常规重试 | ❌ 取决于客户端 |
| **按任务防死循环预算** | ✅ 本地 `HTTP 400` + 重复窗口拦截（`X-Magpie-Task-Id`） | ❌ 无内置 | ❌ 死循环悄悄烧账单 |
| **手机一键急停** | ✅ 局域网 HTTPS PWA + `~80 KiB` 正式签名 APK → `HTTP 503` | ❌ 无内置 | ❌ 无法远程熔断 |
| **配置逐字节还原** | ✅ 无损 `.magpie-rust.bak` | 覆盖配置 | ❌ 需手动备份 |
| **隐私脱敏** | ✅ `magpie-rust privacy on`（稳定占位符、JSON/SSE/跨协议还原、仅存内存） | ✅ 内置 | ❌ 原文直传上游 |
| **费用统计** | ✅ 内置标价表 + `price set` 覆盖，`quota` 按维度汇总费用 | ✅ 内置 | ❌ 自行核对账单 |
| **`usage` 路由** | ✅ `failover` / `round-robin` / `usage`（用量最少优先） | ✅ 内置 | ❌ 手动切换 |
| **局域网共享 + 每调用方限额** | ✅ `magpie-rust share on` + `key add`（SHA-256 哈希、日 token / 月费用限额 → `429`、`/api/status` 鉴权） | ✅ 内置 | ❌ 只能直接分发原始 Key |
| **`pace` 路由** | ✅ `routing=pace`（按 `剩余额度 / 距重置时间` 分配，配合 `--quota-limit` / `--quota-reset`） | ✅ 内置 | ❌ 手动切换 |
| **适用人群（Who it's for）** | 用 API Key / coding plan（GLM、Kimi、DeepSeek）/ 本地模型，或想给自有订阅套安全带防 `429` 与防烧账单的用户 | 想跨 Agent 共享已登录 ChatGPT Pro / Claude Max / Copilot 订阅的用户 | 单个 Key、低频手动调用 |

<sub>**可复现数据出处：** 二进制与安装包体积来自 `gh release view v0.12.3` 与 `gh api repos/yetone/magpie/releases/latest`（`v0.1.7254`）；延迟与常驻内存来自 Apple M5 上 `v0.5.0` 本机 mock 基准（`cargo run --release --locked --example overhead -- target/release/magpie-rust`）。</sub>

> **适用范围与订阅透传：** 专为 API Key、按 Key 计费的 coding plan（GLM、Kimi、DeepSeek 等）和本地模型打造，同时支持**同 Agent 订阅透传**（`magpie-rust claude passthrough`：原样透传自己的订阅请求，叠加防死循环预算、手机急停与可选 `429` 换 API Key）
>
> 用 `magpie-rust auth import codex` 导入已登录的 CLI 凭据（也支持 `claude` 或 `gemini`）。导入的令牌保存在 `~/.config/magpie-rust/magpie.json`（Unix 权限 0600），可用 `magpie-rust auth status` 查看状态。示例 `magpie-rust codex codex-oauth/gpt-5.6-luna`，请按账号可用模型选择。已有自定义 Codex 提供商时用 `codex --profile magpie-rust` 启动。若已使用旧版内嵌配置，先执行 `magpie-rust disconnect codex` 再重新绑定。

### 一行命令安装

```sh
brew install wnzai/tap/magpie-rust
# 或通过脚本安装（macOS arm64 / Linux x86_64）：
curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh

# 或一键迁移原版 Magpie 的 providers、多 Key 池与 quotaGroups（0600 落盘且绝不回显密钥）：
magpie-rust import-magpie --dry-run && magpie-rust import-magpie

# 添加账号（密钥只放在环境变量里）
magpie-rust provider add anthropic --api-key-env ANTHROPIC_API_KEY
magpie-rust provider add openai --api-key-env OPENAI_API_KEY
magpie-rust provider add deepseek --api-key-env DEEPSEEK_API_KEY
# 跨套餐建一个故障转移组
magpie-rust group add opus-pool models=anthropic/claude-opus-5-5,openai/gpt-5.5,deepseek/deepseek-v4 routing=failover
# 绑定 Agent，再保存成场景
magpie-rust claude group/opus-pool
magpie-rust codex deepseek/deepseek-v4
magpie-rust save work && magpie-rust use work
# 启动、自检、查看用量台账
magpie-rust up && magpie-rust doctor && magpie-rust quota
```

支持 macOS arm64 / Linux x86_64。脚本先校验 `.sha256`，再把 `magpie-rust`安装到 `~/.local/bin`。Windows 请在 Releases 下载 `.zip`。

### 🤖 或者，让 AI Agent 替你装

> 从 github.com/wnzai/magpie-rust 安装 magpie-rust（用 `brew install wnzai/tap/magpie-rust` 或带 checksum 校验的安装脚本），用 `magpie-rust provider add` 添加我的 Provider，创建一个故障转移组，用 `magpie-rust claude group/<name>` 绑定我的 Agent，运行 `magpie-rust up` 和 `magpie-rust doctor`，最后在不产生付费请求的前提下展示 `magpie-rust quota`。

### 下载（v0.12.6）

| macOS | Windows | Linux | Android 熔断端 |
| :---: | :---: | :---: | :---: |
| [`.dmg` arm64](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-desktop-macos-arm64.dmg) | [`.msi`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-desktop-windows-x64.msi) · [`.exe`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-desktop-windows-x64.exe) | [`.AppImage`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-desktop-linux-x64.AppImage) · [`.deb`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-desktop-linux-x64.deb) | [`.apk`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-android-v0.12.6-vc40-release.apk) |
| [CLI `.tar.gz`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-macos-arm64.tar.gz) | [CLI `.zip`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-windows-x86_64.zip) | [CLI `.tar.gz`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-linux-x86_64.tar.gz) | [`SHA256SUMS.txt`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/SHA256SUMS.txt) |

> [!TIP]
> **macOS 桌面安装** · 脚本核对 SHA-256 并保留已有配置。
> ```sh
> curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.6/scripts/install.sh | sh -s -- --desktop v0.12.6
> ```
> [首次使用与系统拦截说明](docs/first-run.md#中文) · macOS (ad hoc) / Windows (unsigned)

> [!TIP]
> **各端检查更新与升级：** CLI 运行 `magpie-rust update`，桌面端打开 **设置 → 版本更新**，Android 熔断端点击 **Check for updates**。仅提醒稳定版、24 小时限频、3 秒超时离线不阻塞、不上传任何用户数据、绝不静默安装，升级保留全部配置。可通过 `magpie-rust update --auto off`、`MAGPIE_RUST_NO_UPDATE_CHECK=1` 或 GUI 开关随时关闭。老版本（`v0.9.2` 及以前）首次升级步骤见 [deployment.md](docs/deployment.md#upgrading-from-v092-or-earlier-first-time-upgrade)。

> [!NOTE]
> **诚实说明：** 官网舞台、GIF 与截图均为模拟或 mock 数据，不会连接你的电脑。开销数据来自 v0.5.0 本机 mock 基线。v0.8.0 起首次运行时会自动迁移旧版配置与备份，保证 `disconnect` 仍可逐字节还原。

## 隐私脱敏、局域网共享与 `pace` 路由

### 内存级隐私脱敏

```sh
magpie-rust privacy on
```

请求发出前自动将 API Key、私钥、token、邮箱、通过校验的卡号/证件号替换为稳定占位符（如 `{{API_KEY_xxxx}}`，避免破坏 prompt 缓存），在 JSON、SSE 流式及跨协议工具调用响应中原样还原。原始值只存在进程内存中、绝不落盘，`magpie-rust quota` / `status` 显示本次会话脱敏次数。

### 局域网共享与每调用方限额

```sh
magpie-rust share on --listen 0.0.0.0:8787
magpie-rust key add teammate --daily-tokens 200000 --monthly-usd 20 --models group/opus-pool
magpie-rust key list && magpie-rust quota
```

- **默认关闭：** 默认只监听 `127.0.0.1:8787`；运行 `share on` 后才会监听局域网并打印本机局域网访问地址。
- **调用方 Key 与限额：** `key add` 只在生成时显示一次明文 `mgp_...` Key，落盘仅存 SHA-256 哈希，校验采用常数时间比较且绝不写进日志。开启共享后，局域网无 Key 或错误 Key 一律返回 `401`（本机 `127.0.0.1` 默认免 Key，加 `--require-key-local` 可强制本机也校验）；超出日 token 或月费用限额返回 `429`，并在响应体写明 `limit_name`、重置时间 `reset_at` 与 `Retry-After`。`magpie-rust quota`（含 `--json`）同步新增按调用方汇总。
- **状态接口与手机急停鉴权边界：** 局域网监听时，`/api/status` 同样校验调用方 Key（加 `--require-key-local` 时本机亦校验），且绝不输出任何 Key 或哈希。手机急停继续沿用独立的局域网 HTTPS 配对机制（`companion.py` 监听 `:9443`，一次性二维码/链接换取 24 小时 `HttpOnly` 会话，手机端不存任何上游 Key）。

### `pace` 与 `usage` 路由的区别

- **`usage`**（`routing=usage`）：直接按台账中**累计已用 token 最少**的账号优先，适合各账号额度相同或没有重置周期的场景。
- **`pace`**（`routing=pace`）：按每个账号的 **`剩余额度 / 距离下次重置的秒数`** 从高到低排序（读取 provider 的 `--quota-limit`、`--quota-reset daily|weekly|monthly` 以及台账当前周期已用量）。剩余越多、越快重置的账号优先消耗，避免临近重置时白白浪费额度：

```sh
magpie-rust provider add plan-a --api-key-env PLAN_A_KEY --quota-limit 500000 --quota-reset daily
magpie-rust provider add plan-b --api-key-env PLAN_B_KEY --quota-limit 2000000 --quota-reset monthly
magpie-rust group add paced-pool models=plan-a/claude-opus-5-5,plan-b/claude-opus-5-5 routing=pace
```

## 为什么比 [Magpie](https://github.com/yetone/magpie) 做得更少？

Magpie-Rust 原样转发模型名和 /v1/models，不维护容易失步的目录，也不内置插件市场、MCP Hub 或自动分类器。默认只需一个 API，需要时再按协议分流。

桌面端和 CLI 共用接线逻辑。先关闭客户端。接入时逐文件备份到 `.magpie-rust.bak` 并写入 `.magpie-rust.json` 标记。断开时原样还原或删除本次新建的文件。若文件被另行修改，需先手动合并。`magpie-rust doctor` 默认输出人可读检查清单（加 `--json` 保留机器格式），检查端口、TCP 延迟和接入状态。用 `--home DIR` 或 `MAGPIE_RUST_HOME`（旧名 `MAGPIE_RUST_HOME`）隔离环境。

```sh
magpie-rust init --upstream http://127.0.0.1:8080
magpie-rust connect all
magpie-rust doctor
magpie-rust serve --anthropic-upstream http://127.0.0.1:8081 --openai-upstream http://127.0.0.1:8082 --fallback http://127.0.0.1:8083,http://127.0.0.1:8084
```

`magpie-rust connect <claude|codex|opencode|all>` · `magpie-rust disconnect <claude|codex|opencode|all>` · `magpie-rust doctor --home DIR`

| CLI | 环境变量 | API |
| --- | --- | --- |
| `--home` | `MAGPIE_RUST_HOME` | 隔离网关与客户端配置目录 |
| `--anthropic-upstream` | `MAGPIE_RUST_ANTHROPIC_UPSTREAM` | /v1/messages |
| `--openai-upstream` | `MAGPIE_RUST_OPENAI_UPSTREAM` | /v1/responses · /v1/responses/* · /v1/chat/completions · /v1/models |
| `--fallback` | `MAGPIE_RUST_FALLBACK_UPSTREAMS` | URL,URL |
| `--anthropic-api-key` | `MAGPIE_RUST_ANTHROPIC_API_KEY` | 仅用于转发至 Anthropic 的独立凭据（仅限 CLI/环境变量，不写入配置文件） |
| `--openai-api-key` | `MAGPIE_RUST_OPENAI_API_KEY` | 仅用于转发至 OpenAI 的独立凭据（仅限 CLI/环境变量，不写入配置文件） |
| `--shared-idempotency` | `MAGPIE_RUST_SHARED_IDEMPOTENCY` | 允许携带非空 `Idempotency-Key` 的 POST 请求在 5xx/超时故障时安全切换 |
| `--failover-on-5xx` | `MAGPIE_RUST_FAILOVER_ON_5XX` | 显式允许路由组在无幂等键时对 5xx/超时执行 POST 故障转移（用户自行承担潜在重复计费风险） |

路由组（`group/<name>`）仅按路径匹配（同协议原样透传 `?beta=true` 等查询串），默认**仅在能确定上游未处理未计费的情况下**自动切换：TCP 连接失败、HTTP `429` 限流、以及 `402`/`422` 明确额度耗尽。对于 `500`/`502`/`503`/`504` 或读超时等无法确认是否已处理的错误，默认**绝不自动重放 POST**（原样返回 5xx 并附带 `x-magpie-failover-skipped` 响应头与 `failover_blocked` 日志）；需要 5xx 切换时可配合 `--shared-idempotency` + 非空 `Idempotency-Key`，或显式开启 `--failover-on-5xx`。流开始后或 HTTP 200 空回复绝不切换。**只配置可信地址。同协议目标会收到原始请求体和 Authorization 或 x-api-key；跨协议桥接与切换绝不会把一家厂商的凭据转发给另一家厂商。无遥测。**

### 跨协议桥接与安全故障转移

标准同协议路径（`/v1/messages`、`/v1/chat/completions`、`/v1/responses`、`/v1/responses/*`）默认原样透传（含查询串）给对应协议的上游，完整保留各厂商原生能力（包括 `previous_response_id`、`store`、`reasoning`、内置工具等）。

需要协议转换或跨协议故障转移时：

- **跨协议桥接（实测兼容真实 Claude Code 与 Codex CLI 0.179.0 请求体，支持 JSON 与 SSE）：**
  - `POST /bridge/v1/messages`（及路由组 `/v1/messages` → OpenAI Chat 或 OpenAI Responses）：支持字符串与数组型 `system`、Anthropic `image`（base64/URL）↔ `image_url`/`input_image`、`document`（PDF base64/URL）↔ `file`/`input_file`、`web_search_20250305` ↔ `web_search_options`/`web_search_preview`、`thinking` / `output_config.effort` ↔ `reasoning_effort` / `reasoning`（并反向将 Chat `reasoning_content` / Responses `reasoning` 摘要转为 Anthropic `thinking` 块），以及并行 `tool_use` 与字符串/数组 `tool_result`。
  - `POST /bridge/v1/chat/completions`（及路由组 `/v1/chat/completions` → Anthropic）：文本、`image_url`（base64/URL）、PDF `file`、`web_search_options`/`web_search_preview` → `web_search_20250305`、`strict: true` 工具模式与 `response_format`（`json_schema`/`json_object`）降级为 `input_schema` + system 约束、并行工具调用、连续 `tool` 结果合并为 `tool_result`，以及 `reasoning_effort` ↔ `thinking` / `reasoning_content`。
  - `POST /bridge/v1/responses`（及路由组 `/v1/responses` → Anthropic）：文本、`input_image`、PDF `input_file`、`instructions`/前置 `developer`/`system`、`function` 工具（含 `strict: true`）、`text.format`（`json_schema`/`json_object`）、`web_search`/`web_search_preview` → `web_search_20250305`、并行 `function_call`/`function_call_output`、`reasoning.effort` ↔ Anthropic `thinking` → Responses `reasoning` 摘要条目（JSON 与 SSE）、网关本地会话存储（`previous_response_id`、`store: true`、`conversation`，支持 TTL、LRU 上限与可选 `--persist-sessions` 落盘，跨协议时自动展开历史为完整 `messages`），并完整输出 `response.created` → `response.completed`/`response.incomplete` SSE 生命周期。
- **无法转换时明确拒绝与可见诊断（绝不静默吞掉）：** `/bridge/v1/responses/*` 子资源路径（检索/删除/取消/input_items）、`background: true`、`item_reference`、本地会话库中不存在或已过期的 `previous_response_id`、无对等的服务端工具（`file_search`、`code_interpreter`、`computer_use_preview`、`image_generation`、`mcp`、Anthropic `computer_*`/`bash_*`）、音频块（`audio`/`input_audio`）、无内联数据的 OpenAI 服务端 `file_id` 与未知 `include` 项保持 fail-closed（`400` + `x-should-retry: false`）。当路由组内备援被跳过时，会记录 `candidate_skipped` 日志并在响应头返回 `x-magpie-skipped-targets` 与 `x-magpie-failover-skipped` 说明原因。
- **跨厂商凭据隔离：** `/bridge/v1/chat/completions` 和 `/bridge/v1/responses` 绝不把 OpenAI 的 `Authorization: Bearer` 发往 Anthropic；必须配置 `--anthropic-api-key`（`MAGPIE_RUST_ANTHROPIC_API_KEY`）或显式提供 `x-api-key`，否则返回 `401`。独立密钥不会写入 `magpie-rust.env`，也不会出现在 `/api/status` 或 stderr 日志中。
- **5xx 幂等保护：** 遇到 `503` 等模糊 5xx 错误时，POST 切换仅在启用 `--shared-idempotency` + 非空 `Idempotency-Key`（或路由组显式开启 `--failover-on-5xx`）时触发。包含有状态或不可转换字段的请求绝不会静默丢弃备援，而是通过日志与响应头明确告知跳过原因。

```sh
# 示例：OpenAI 为主，故障时安全跨协议切换到 Anthropic（独立凭据 + 显式幂等）
MAGPIE_RUST_ANTHROPIC_API_KEY="$ANTHROPIC_API_KEY" \
magpie-rust serve \
  --upstream https://api.openai.com \
  --openai-upstream https://api.openai.com \
  --anthropic-upstream https://api.anthropic.com \
  --shared-idempotency
```

`GET /api/status` → `upstreams`, `current_upstream`, `failover_count`, `failovers` · [CLI / Desktop](docs/architecture.md) · [v0.12.6 发布说明](docs/releases/v0.12.6.md)

另外还返回账号池字段：`providers`（名称、协议、模型、优先级、`enabled`、`api_key_source`，不含密钥本身）、`groups`（策略与有序 `provider/model` 目标）、`profiles` 与 `active_profile`、`agent_routes`（Agent → `provider/model` 或 `group/name`）、`gate`（手机熔断状态）以及 `usage_ledger`（按 Provider / 路由组 / Agent 统计的请求数、429/503 次数、故障转移与 Token）。`/api/status` 作为别名保留。




> Magpie-Rust 统计的是**请求体字节数**，以及上游主动报告的模型 token。这些都是用于护栏的用量估算，不是真实账单，也不代表费用。

重启清空内存，最多 4096 个任务和 4096 个活跃摘要。无内置鉴权或负载均衡。

<a id="start"></a>

## 安装

需要 Rust 工具链（MSRV 1.88+）和 Cargo。

```sh
git clone https://github.com/wnzai/magpie-rust.git && cd magpie-rust
cargo build --release --locked
```

也可以直接用 `cargo install --path . --locked`，把二进制装到 `~/.cargo/bin`。

Linux x86_64 和 macOS arm64 可直接通过 Homebrew 安装，或运行校验 `.sha256` 的预编译安装脚本：

```sh
brew install wnzai/tap/magpie-rust
# 或：
curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh             # 最新版本
curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.6/scripts/install.sh | sh -s -- v0.12.6  # 指定版本
```

如果提示 `~/.local/bin` 不在 `PATH` 中，按提示执行那行 `export PATH=...`。

Docker Compose 只在宿主机回环地址 `127.0.0.1:8787` 上发布端口：

```sh
MAGPIE_RUST_UPSTREAM=http://upstream.example.invalid:8080 docker compose up --build
curl --fail http://127.0.0.1:8787/healthz
```

更多预编译安装、容器和健康检查细节见[部署说明](docs/deployment.md)，各平台的验证范围见[支持矩阵](docs/support-matrix.md)。

## 桌面 App

Magpie-Rust 桌面版（`app/`，Tauri 2）包装同一个 `magpie-rust` 二进制：一键启动和停止网关，像 `magpie-rust init` 一样写配置，为 Claude Code、Codex、OpenCode 显示可复制的接入命令，并可修改预算和重复窗口。面板每秒读取网关本机的 `GET /api/status`，显示各任务的预算进度条、上游连通性、p50/p99 延迟，以及最近请求（被拦下的标红并显示原因）。亮暗主题和界面语言跟随系统（支持八种语言，可在顶栏手动切换）。

<table><tr>
<td width="78%"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dashboard-zh-dark.png" />
  <img src="docs/screenshots/app-dashboard-zh-light.png" alt="Magpie-Rust 桌面版 v0.12.3 真实界面（使用模拟状态数据渲染，并非真实付费调用）：可逆的客户端接线、故障转移记录、按任务预算与本地拦截的请求。" width="100%" />
</picture></td>
<td width="22%"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/phone-dark.png" />
  <img src="docs/screenshots/phone-light.png" alt="手机熔断端：从手机一键暂停新请求（mock.local）" width="100%" />
</picture></td>
</tr></table>

<sub>Magpie-Rust 桌面版 v0.12.3 真实界面（使用模拟状态数据渲染，并非真实付费调用）：可逆的客户端接线、故障转移记录、按任务预算与本地拦截的请求。</sub>

[Magpie-Rust Desktop v0.12.6](https://github.com/wnzai/magpie-rust/releases/tag/v0.12.6) · macOS arm64 (`.dmg`) · Windows x64 (`.msi`, `.exe`) · Linux x64 (`.AppImage`, `.deb`) · [Android Companion APK (`v0.12.6`, `versionCode=31`，本地离线固定密钥签名)](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-android-v0.12.6-vc40-release.apk)

macOS `.dmg` 已做完整 ad-hoc 签名（`codesign --verify --deep --strict` 通过，未做 Apple 公证），推荐用 `install.sh --desktop` 校验安装，若从浏览器下载 `.dmg`，在 macOS 15+ 需前往 **系统设置 → 隐私与安全性 → 仍要打开**；Windows 安装包未签名，SmartScreen 可能会提示；Android APK 校验指纹见 [`mobile/android/SIGNING.md`](mobile/android/SIGNING.md)。本地构建桌面版：

```sh
cargo build --release --locked
mkdir -p app/src-tauri/binaries
cp target/release/magpie-rust "app/src-tauri/binaries/magpie-rust-$(rustc -vV | sed -n 's/host: //p')"
cd app && npm ci && npx tauri build
```

`npm test`（vitest）和 `npm run screenshots`（无界面 Chrome，接 mock 状态数据）不打开窗口即可测试界面；`app/src-tauri` 下的 `cargo test` 会驱动真实二进制完成 init、启动、读取状态、停止。

### 状态接口

`GET /api/status` 只响应来自回环地址且 `Host` 为本机的请求（其他请求返回 `403`，也能挡住 DNS rebinding 网页）。返回字段：`version`、`uptime_s`、`config`（监听地址、上游和全部预算参数）、`upstream`（每 10 秒 TCP 探测一次的 `reachable`、`target`、`connect_ms`、`error`）、`latency`（已转发请求的 `samples`、`p50_ms`、`p99_ms`）、`tasks`（按任务标识列出 `requests` 和 `input_bytes` 的 `used` / `limit` / `remaining`，以及 `output_bytes` 和 `model_tokens`）、`recent_requests`（最近 200 条：`method`、不含查询串的 `path`、`status`、`duration_ms`、`blocked`、`reason`、`task`）。不包含任何 API key、请求体、查询串或模型文本。

### 免费起步路线（零付费 Key 也能直接跑通）

```sh
# Ollama 本地模型（完全离线，无需 API Key）
magpie-rust provider add ollama --models qwen3-coder

# Gemini API 免费额度 Key
magpie-rust provider add gemini --api-key-env GEMINI_API_KEY --models gemini-2.5-flash

# OpenRouter 免费模型
magpie-rust provider add openrouter --api-key-env OPENROUTER_API_KEY --models deepseek/deepseek-r1:free
```

### 订阅透传模式（自有订阅照常用 + 安全带 + 429 自动切 Key）

透传模式下无需导入 OAuth 凭证：客户端自带的 `Authorization` / `x-api-key` 原样发往对应官方端点，绝不落盘、绝不进日志，中间叠加防死循环预算、重复拦截、手机急停与用量台账：

```sh
# 1. 一条命令给自有订阅套安全带
magpie-rust claude passthrough && magpie-rust up

# 2. 或在订阅触发 429 时自动切到自己的 API Key 备援组：
magpie-rust provider add claude-sub --protocol anthropic --base-url https://api.anthropic.com --auth passthrough
magpie-rust provider add deepseek --api-key-env DEEPSEEK_API_KEY
magpie-rust group add sub-fallback models=claude-sub/*,deepseek/deepseek-chat routing=failover
magpie-rust claude group/sub-fallback && magpie-rust up
```

## 最小命令

```sh
magpie-rust init --upstream http://127.0.0.1:8080   # 写入 ~/.config/magpie-rust/magpie-rust.env 和 Codex、OpenCode 配置
magpie-rust serve                                   # 监听 http://127.0.0.1:8787
```

把客户端的 base URL 指向 `http://127.0.0.1:8787`（Codex 和 OpenCode 用 `http://127.0.0.1:8787/v1`）。三种客户端的具体配置见 [接入客户端](#clients)。上游地址不要带 `/v1`，客户端路径和查询串会接在上游基地址之后。

<a id="clients"></a>

## 接入客户端

只配置可信地址。每次尝试都会转发原始请求体和 Authorization 或 x-api-key。无遥测。

**Claude Code** (Anthropic Messages API, `x-api-key`)

```sh
export ANTHROPIC_BASE_URL=http://127.0.0.1:8787
export ANTHROPIC_API_KEY=sk-ant-...        # sent as x-api-key
claude
```

**Codex** (OpenAI Responses API, `Authorization: Bearer`)

将 `magpie-rust init` 生成的配置复制到 Codex 目录。

```sh
cp ~/.config/magpie-rust/codex.config.toml "${CODEX_HOME:-$HOME/.codex}/magpie-rust.config.toml"
export OPENAI_API_KEY=sk-...
codex --profile magpie-rust
```

`codex.config.toml` 的内容如下。

```toml
model = "gpt-5.5"
model_provider = "magpie-rust"

[model_providers.magpie-rust]
name = "Magpie-Rust"
base_url = "http://127.0.0.1:8787/v1"
env_key = "OPENAI_API_KEY"
wire_api = "responses"
```

**OpenCode** (OpenAI Chat Completions, `Authorization: Bearer`)

```sh
export OPENAI_API_KEY=sk-...
OPENCODE_CONFIG=~/.config/magpie-rust/opencode.json opencode
```

也可以把以下 `provider.magpie-rust` 合并到项目的 `opencode.json`。

```json
{
  "$schema": "https://opencode.ai/config.json",
  "provider": {
    "magpie-rust": {
      "npm": "@ai-sdk/openai-compatible",
      "name": "Magpie-Rust",
      "options": { "baseURL": "http://127.0.0.1:8787/v1", "apiKey": "{env:OPENAI_API_KEY}" },
      "models": { "gpt-5.5": { "name": "gpt-5.5" } }
    }
  },
  "model": "magpie-rust/gpt-5.5"
}
```

通过 `magpie-rust init --model <name>` 为 Codex 和 OpenCode 选择上游支持的模型。2026-12-22 已用 Claude Code 2.1.332、codex-cli 0.179.0、opencode 1.19.6 分别通过本地 mock 完成含工具调用的流式对话，见 [请求回放](tests/clients.rs)。

| 客户端 | 设置任务请求头 |
| --- | --- |
| Claude Code | `export ANTHROPIC_CUSTOM_HEADERS='X-Magpie-Task-Id: refactor-42'` |
| Codex | `[model_providers.magpie-rust]`: `http_headers = { "X-Magpie-Task-Id" = "refactor-42" }` |
| OpenCode | `provider.magpie-rust.options`: `"headers": { "X-Magpie-Task-Id": "refactor-42" }` |

## 配置示例

参数优先级为 CLI 参数、`MAGPIE_RUST_*` 环境变量、配置文件（`$MAGPIE_RUST_CONFIG`，默认 `~/.config/magpie-rust/magpie-rust.env`）：

```sh
export MAGPIE_RUST_UPSTREAM=http://127.0.0.1:8080
export MAGPIE_RUST_LISTEN=127.0.0.1:8787
export MAGPIE_RUST_MAX_TASK_REQUESTS=16
export MAGPIE_RUST_DUPLICATE_WINDOW_MS=2000
magpie-rust serve
```

| CLI 参数 | 环境变量 | 默认值 |
| --- | --- | --- |
| `--listen` | `MAGPIE_RUST_LISTEN` | `127.0.0.1:8787` |
| `--upstream` | `MAGPIE_RUST_UPSTREAM` | 必填 |
| `--max-request-bytes` | `MAGPIE_RUST_MAX_REQUEST_BYTES` | 1,048,576 |
| `--max-task-requests` | `MAGPIE_RUST_MAX_TASK_REQUESTS` | 32 |
| `--max-task-input-bytes` | `MAGPIE_RUST_MAX_TASK_INPUT_BYTES` | 8,388,608 |
| `--duplicate-window-ms` | `MAGPIE_RUST_DUPLICATE_WINDOW_MS` | 2,000（0 表示关闭） |
| `--max-identical-requests` | `MAGPIE_RUST_MAX_IDENTICAL_REQUESTS` | 3 |
| `--max-attempts` | `MAGPIE_RUST_MAX_ATTEMPTS` | 1 |
| `--retries` | `MAGPIE_RUST_RETRIES` | 0 |
| `--shared-idempotency` | `MAGPIE_RUST_SHARED_IDEMPOTENCY` | `false` |
| `--failover-on-5xx` | `MAGPIE_RUST_FAILOVER_ON_5XX` | `false` |
| `--persist-sessions` | `MAGPIE_RUST_PERSIST_SESSIONS` | `false` |
| `--privacy` | `MAGPIE_RUST_PRIVACY` | `false` |
| `--share` | `MAGPIE_RUST_SHARE` | `false` |
| `--require-key-local` | `MAGPIE_RUST_REQUIRE_KEY_LOCAL` | `false` |
| `--anthropic-api-key` | `MAGPIE_RUST_ANTHROPIC_API_KEY` | 未设置（仅限 CLI/环境变量） |
| `--openai-api-key` | `MAGPIE_RUST_OPENAI_API_KEY` | 未设置（仅限 CLI/环境变量） |

所有布尔环境变量（`MAGPIE_RUST_SHARED_IDEMPOTENCY`、`MAGPIE_RUST_FAILOVER_ON_5XX`、`MAGPIE_RUST_PERSIST_SESSIONS`、`MAGPIE_RUST_PRIVACY`、`MAGPIE_RUST_SHARE`、`MAGPIE_RUST_REQUIRE_KEY_LOCAL`、`MAGPIE_RUST_NO_UPDATE_CHECK`）均接受 `true`/`false`、`1`/`0`、`yes`/`no`（不区分大小写）。

任务级预算需要请求带上 `X-Magpie-Task-Id`。标识由 1 到 64 个 ASCII 字母、数字、点、连字符或下划线组成，无效标识返回 400。

```sh
curl -s http://127.0.0.1:8787/v1/chat/completions \
  -H "Authorization: Bearer $YOUR_KEY" \
  -H "X-Magpie-Task-Id: refactor-42" \
  -H "Content-Type: application/json" \
  -d '{"model":"local","messages":[{"role":"user","content":"hi"}]}'
```

## 默认本机绑定

默认监听 `127.0.0.1:8787`，只接受本机连接。端口被占用时会提示改用 `--listen`；传 `--listen 127.0.0.1:0` 可让系统分配端口。如需监听其他地址，必须显式设置 `--listen`。网关本身没有鉴权，绑定到非回环地址前请自行评估风险。

## 隐私边界

- Magpie-Rust 不读取密钥文件。`Authorization` 或 `x-api-key` 由客户端请求头传入，并原样转发给上游。
- stderr 日志只记录时间、路径、状态码、估算字节、尝试次数、错误原因和响应用量，不记录查询串、请求体、`Authorization`、`x-api-key`、原始任务标识和模型文本。
- 任务与客户端凭据（`Authorization` 和 `x-api-key`）绑定隔离，响应统计用进程内编号关联任务。
- 网关只向 `--upstream` 指定的地址发请求，没有遥测，也没有其他外部连接。

## 行为说明

- **单请求预算**：按请求体字节计量。正常转发的响应带 `x-magpie-estimate-bytes` 和 `x-magpie-limit-bytes`。超限返回 400 和 `x-should-retry: false`，错误 JSON 含可读的 `error.message`（说明该调哪个参数）以及 `reason`、`estimate`、`limit` 和 `unit`。返回 400 而不是 429，是因为 Claude Code、Codex 和 OpenCode 会把 429 当作上游限流反复重试或隐藏原因。没有 Content-Length 时，拒绝响应里的字节估算是已知下界。
- **任务预算**：同一任务的并发请求共用累计请求次数和请求体字节额度。额度在连接上游前扣除，连接失败后不退回。被预算或重复检测拒绝的请求不计入额度。超限时 `reason` 为 `task_requests_exceeded` 或 `task_input_bytes_exceeded`。
- **重复阻断**：摘要由方法、路径与查询串、客户端凭据（`Authorization` 和 `x-api-key`）、任务身份和原始请求体组成。窗口从首次收到该摘要时起算，达到 `--max-identical-requests` 后返回 400（`duplicate_request`）。最多跟踪 4096 个活跃摘要，容量用尽时返回 `duplicate_tracker_capacity`。
- **重试**：只有上游连接失败会重试，次数同时受 `--max-attempts` 和 `1 + --retries` 约束，耗尽后返回带计数的 502。最终上游的 HTTP 错误码和响应体原样转发。
- **SSE 保护**：逐事件转发，保留原始字节顺序。Chat 流中若某个 choice 以 `tool_calls` 结束但没有可用工具增量，网关会中断流（`empty_tool_calls`）；`/v1/responses` 透传流会校验 Responses SSE 事件生命周期（`response.created` → 输出项开始/增量/结束 → `response.completed`/`incomplete`/`failed`/`cancelled`）与工具参数 JSON，未收到终态事件即 EOF 截断（`incomplete_responses_stream`）、生命周期违例（`responses_lifecycle_error`）或上游断流（`upstream_body_error`）都会报错中断并记为 `complete: false`；跨协议桥接流在断流、截断、上游错误或非法工具 JSON 时绝不发送 `[DONE]` / `message_stop` / `response.completed`。流开始后不再重试。
- **用量统计**：stderr 的 `response_usage` 事件记录写出的响应体字节数、响应是否完整、上游报告的 token，以及任务累计值。缺失字段记为 `null`。输出字节和 token 只做统计，不参与额度判断。

## 当前限制

- 所有状态只存在进程内存中，重启即清零。最多接纳 4096 个任务。
- 预算单位是请求体字节，不是 token，也不是金额。
- JSON 用量解析最多检查 1 MiB 未压缩响应体。SSE 要求未压缩，且单个事件不超过 1 MiB，压缩的 SSE 会返回 `unsupported_sse_encoding`。
- 重启清空内存，最多 4096 个任务和 4096 个活跃摘要。无内置鉴权或负载均衡。
- 不是 Magpie 的完整替代品。

<a id="help"></a>

## 故障排查

| stderr / HTTP | 原因和处理方法 |
| --- | --- |
| `magpie-rust: no upstream configured. Run magpie-rust init --upstream <URL> ...` | 未指定上游。运行 `magpie-rust init --upstream <URL>` 或设置 `MAGPIE_RUST_UPSTREAM`。 |
| `magpie-rust: 127.0.0.1:8787 is already in use, probably by another magpie-rust ...` | 端口被占用。停止其他进程，或使用 `--listen 127.0.0.1:<port>` 并更新客户端地址。 |
| `drop the trailing /v1: clients already send /v1/... paths` | 删除上游地址末尾的 `/v1`。 |
| stderr `upstream_unreachable` at start; client shows `502 Magpie-Rust: could not connect to the upstream ...` | 启动上游或修正 `--upstream`，需要重试时使用 `--retries 2 --max-attempts 3`。 |
| `400 Magpie-Rust: request body is N bytes, over the per-request limit of 1048576 ...` | 压缩会话或调高 `--max-request-bytes`（最高 64 MiB）。Claude Code 首轮就约 90 KB。 |
| `400 Magpie-Rust: this task already used its 32 requests ...` / `... over its limit of ...` | 更换 `X-Magpie-Task-Id`，或调高 `--max-task-requests` / `--max-task-input-bytes`。 |
| `400 Magpie-Rust: identical request #4 inside the duplicate window ...` | 2 秒内提交了 4 次相同请求。检查重试循环，调高 `--max-identical-requests` 或用 `--duplicate-window-ms 0` 关闭检测。 |
| `400 Magpie-Rust: X-Magpie-Task-Id must be sent once, as 1-64 characters ...` | 检查任务标识是否合法，确保请求头只发送一次。 |

<a id="performance"></a>

## 网关开销

在 Apple M5（10 核）、macOS 26.5 上，用 release 构建对本进程内立即响应的 mock 上游实测，每个请求带 4 KiB 请求体和 `x-api-key`。流式回复是 22 个逐块发送的 Anthropic 风格 SSE 事件。“直连”指同一客户端不经 Magpie-Rust 直接请求 mock，取三次运行的中位数：

**v0.4.x · 2026-12-22** · [v0.12.3 ↗](docs/releases/v0.12.3.md#local-verification)

| 场景 | 直连 p50 | 经 Magpie-Rust p50 | 直连 p99 | 经 Magpie-Rust p99 | 直连吞吐 | 经 Magpie-Rust 吞吐 |
| --- | --- | --- | --- | --- | --- | --- |
| 非流式 JSON | 35 µs | 87 µs（+51 µs） | 67 µs | 108 µs（+41 µs） | 39,300 req/s | 15,300 req/s |
| 流式 SSE | 201 µs | 285 µs（+82 µs） | 258 µs | 329 µs（+69 µs） | 23,000 req/s | 7,400 req/s |

延迟是 200 次预热后的 2,000 次串行请求，使用默认参数。吞吐是 32 个并发连接持续 5 秒，并设 `--duplicate-window-ms 0`，因为默认的重复追踪器在 2 秒窗口内最多记录 4,096 个不同请求体，每秒新请求超过约 2,000 个时会返回 `duplicate_tracker_capacity`。Magpie-Rust 常驻内存空闲时 4.6 MiB，压测后 5.6 MiB。

复现：

```sh
cargo build --release --locked
cargo run --release --locked --example overhead -- target/release/magpie-rust
```

## 测试

```sh
cargo test --offline --locked
```

`tests/gateway.rs` 中的集成测试只连接本机 mock 上游。依赖下载后，测试不需要互联网或模型。

## 官网

静态官网在 [`site/`](site/index.html)，使用内嵌 CSS 和[本地语言包](site/languages.js)，不加载外部字体或第三方脚本。[Pages workflow](.github/workflows/pages.yml) 会连同 logo、favicon、hero、终端演示、桌面端截图和 [`assets/social-preview.png`](assets/social-preview.png) 一起发布。

[Image 2.5](assets) · [`brand/`](assets/brand) · `social-preview.png` · `demo-light.gif` · `demo-dark.gif`

## 常见问题（FAQ）

<details>
<summary><strong>接入后会改坏我的 Claude Code / Codex / OpenCode 原配置吗？如何一键无损恢复？</strong></summary>

不会。`magpie-rust connect` 在修改任何配置文件前都会先保存无损的 `.magpie-rust.bak` 备份，并写入 `.magpie-rust.json` 标记（接入前请先关闭对应客户端），写入时保留原文件权限位且备份与标记仅限所有者读写。执行 `magpie-rust disconnect all` 即可逐字节并按原文件权限还原原始配置，或直接清理本次新建的文件。如果接入后你又手动改过该文件，Magpie-Rust 会主动提示而不是覆盖你的修改。

</details>

<details>
<summary><strong>OpenAI ↔ Anthropic 跨协议桥接或 503 故障转移会混用、泄露 API Key 吗？</strong></summary>

绝不会。同协议透传会把原始 `Authorization` 或 `x-api-key` 原样发给对应上游；而跨协议桥接（`/bridge/v1/*`）与跨协议 `503` 切换**严禁**把一家厂商的凭据转发给另一家厂商，必须通过 CLI 参数或环境变量显式提供独立的 `--anthropic-api-key`（`MAGPIE_RUST_ANTHROPIC_API_KEY`）或 `--openai-api-key`（`MAGPIE_RUST_OPENAI_API_KEY`）。独立密钥不会写入 `magpie-rust.env`，也不会出现在 `/api/status` 或 stderr 日志中。

</details>

<details>
<summary><strong>手机熔断开关需要云端服务器或账号吗？</strong></summary>

不需要，纯局域网运行。配套的 `companion.py` 仅在本地局域网提供 HTTPS（`:9443`）服务，通过受手机信任的本地证书和 120 秒一次性二维码/链接配对（24 小时 `HttpOnly` 会话，手机端不存任何模型 API Key）。网关本体始终监听 `127.0.0.1:8787`，且手机端默认只读，仅在显式配置 `--control-dir` 时开放暂停/恢复控制。

</details>

<details>
<summary><strong>和 Magpie 相比，为什么只做精简内核？</strong></summary>

Magpie-Rust 专注于成为一把 `6.7 MiB` 的纯 Rust 本地护栏（空闲内存 `4.6 MiB`、JSON `+61 µs` p50），原样转发上游模型 ID 与 `/v1/models`，刻意砍掉容易失步的模型目录、插件市场、MCP Hub 和自动分类器，把复杂度压到最低，专心做好死循环拦截、任务预算、可逆接线、fail-closed 双向桥接和手机一键熔断。

</details>

<details>
<summary><strong>为什么本地拦截返回 HTTP 400 而不是 429？</strong></summary>

因为 Claude Code、Codex 和 OpenCode 会把 `429` 当作上游限流而继续自动重试或隐藏报错详情；返回 `400` 附带 `x-should-retry: false` 可以让客户端立即停下并直接展示可调整的参数名。CLI 命令名（`magpie-rust`）、配置目录（`~/.config/magpie-rust/`）与 `.magpie-rust.bak` 备份后缀已全面统一，首次运行自动迁移旧版配置。

</details>

<details>
<summary><strong>跨协议桥接与用量统计目前有哪些已知限制？</strong></summary>

- 跨协议桥接对协议上确实无对等语义的请求保持 fail-closed（记录 `candidate_skipped` 日志并在响应头返回 `x-magpie-skipped-targets` / `x-magpie-failover-skipped`）：音频块（`audio` / `input_audio`）、无对等的服务端工具（`file_search`、`code_interpreter`、`computer_use_preview`、`image_generation`、`mcp`、Anthropic `computer_*` / `bash_*` / `text_editor_*`）、`background: true`、`item_reference`、未记录在网关本地会话库或已过期的 `previous_response_id`、无内联数据/URL 的 `file_id`、`/bridge/v1/responses/*` 子资源路径以及未知 `include` 项。
- OpenAI `strict: true` 工具 schema 与 `text.format` / `response_format`（`json_schema` / `json_object`）跨到 Anthropic 时降级为普通 `input_schema` 并在 `system` 末尾追加严格 JSON Schema 约束（非原生受限解码）。
- `magpie-rust quota` 优先读取上游真实 usage（含 SSE 的 `message_delta.usage`、`response.completed.usage` 与路由池 Chat 自动注入的 `stream_options.include_usage`），未返回 usage 的非 2xx 失败请求不再伪造估算，仅在 2xx 响应完全缺失 usage 时按 `字节数 / 4` 估算并在 JSON 台账中标记 `estimated: true`、在表格中标记 `EST` / `~`。

</details>

## 文档导航

| 文档 | 内容说明 |
| --- | --- |
| [发布说明（`v0.12.6`）](docs/releases/v0.12.6.md) | 账本恢复、压缩响应与用量面板 |
| [变更日志（CHANGELOG）](CHANGELOG.md) | 各版本完整变更记录 |
| [架构说明](docs/architecture.md) | 请求链路、护栏机制、桥接边界与暂停门控设计 |
| [部署指南](docs/deployment.md) | 预编译安装、Docker Compose、健康检查与隔离运行参数 |
| [支持矩阵](docs/support-matrix.md) | 已验证平台、客户端版本与功能覆盖范围 |
| [Android 签名说明](mobile/android/SIGNING.md) | 离线发布签名、固定证书指纹与校验和验证步骤 |
| [安全策略](SECURITY.md) | 威胁模型、凭据边界与安全漏洞报告方式 |
| [贡献指南](CONTRIBUTING.md) | 开发流程、代码规范与 PR 检查项 |

## 欢迎贡献与社区

非常欢迎提交 PR——无论是新增更多 AI 编程客户端的一键接线适配、补充跨协议转换与 SSE 边界测试，还是改进 8 国语言文档。

提交 PR 前，请在本地运行验证命令：

```sh
cargo fmt --check && cargo test --locked
```

- 欢迎到 [GitHub Discussions](https://github.com/wnzai/magpie-rust/discussions) 交流配置经验与使用心得。
- 遇到问题或有功能建议请提 [GitHub Issues](https://github.com/wnzai/magpie-rust/issues)。
- 详细协作规范请查阅 [`CONTRIBUTING.md`](CONTRIBUTING.md)。

## 相关项目与致谢上游

> **致谢与免责声明：** 感谢 [@yetone](https://github.com/yetone) 及 **[yetone/magpie](https://github.com/yetone/magpie)** 开创了便捷的多 Provider CLI 路由范式。**Magpie-Rust 为独立开源项目，与 `yetone/magpie` 无任何隶属或授权关系。** 本项目专注于 API Key、按 Key 卖的 coding plan 与本地模型用户，提供 `6.7 MiB` 纯 Rust 安全带（`5xx` 防重复计费、按任务防死循环预算、手机一键急停）。

更多由 [@wnzai](https://github.com/wnzai) 开源的 Rust 与 AI Agent 工具：

- **[UnRattle](https://github.com/wnzai/unrattle)**（[unrattle.online](https://unrattle.online/)）— 把 Anthropic Rattle 语言（`.rt`）毫秒级转换为标准 Rust Cargo 工程（浏览器零安装 WASM + 离线 CLI）。*（与 Magpie-Rust 搭配组成纯 Rust AI 工具链。）*
- **[Curtain](https://github.com/wnzai/curtain)** — 看清并遮蔽计算机操控 Agent 在你 Mac 屏幕上看到的内容（Skydive / Claude Computer Use 本地审计与打码防护层）。
- **[Parachute](https://github.com/wnzai/parachute)** — 发给 AI 前在本地给隐私文本与截图自动打码，并扫描网页隐藏指令。
- **[PortaPlug](https://github.com/wnzai/portaplug)** — 把 OpenAI/Codex 插件无缝转换并运行到 Claude Code / Cursor / OpenCode。

社区友链 · [LINUX DO](https://linux.do/)

[更多工具 ↗](https://github.com/wnzai) · [PixelPatch](https://github.com/wnzai/pixelpatch) · [Kerf3D](https://github.com/wnzai/kerf3d)

## ⭐ Star History

<a href="https://www.star-history.com/?repos=wnzai%2Fmagpie-rust&type=date&legend=top-left">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=wnzai/magpie-rust&type=date&theme=dark&legend=top-left" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=wnzai/magpie-rust&type=date&legend=top-left" />
    <img alt="Star History Chart for wnzai/magpie-rust" src="https://api.star-history.com/chart?repos=wnzai/magpie-rust&type=date&legend=top-left" />
  </picture>
</a>

---

<div align="center">

### **觉得有用，顺手点个 ⭐ Star 支持一下！**

[![Star Magpie-Rust](https://img.shields.io/github/stars/wnzai/magpie-rust?style=for-the-badge&color=2563EB&labelColor=0B0B0E&label=Star%20Magpie-Rust)](https://github.com/wnzai/magpie-rust)

<sub>MIT 开源 · 纯 Rust · 零遥测 · 独立开源项目，与 yetone/magpie 无隶属关系 · 由 <a href="https://github.com/wnzai">@wnzai</a> 维护</sub>

</div>

## 开源协议

[MIT](LICENSE)
