<div align="center">

[English](README.md) · [简体中文](README.zh-CN.md) · **繁體中文** · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [Français](README.fr.md)

<a href="https://wnzai.github.io/magpie-rust/?lang=zh-TW">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/mark-dark.svg" />
  <img src="assets/brand/mark.svg" width="88" height="88" alt="Magpie-Rust" />
</picture>
</a>

<h1>Magpie-Rust</h1>

**給 API Key 用戶的 6.7 MiB 安全帶。**

<a href="https://wnzai.github.io/magpie-rust/?lang=zh-TW">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
  <img src="assets/banner-light.svg" width="100%" alt="Magpie-Rust — 給 API Key 用戶的 6.7 MiB 安全帶：體積小 17 倍、4.6 MiB 記憶體、+61 µs 延遲、429 自動換號與手機一鍵急停" />
</picture>
</a>

### **凌晨 2 點 Claude Code 撞上 `429` 卡死，或者 Agent 無限迴圈一夜燒光你的 API 帳單。**

**Magpie-Rust 是給 API Key 用戶的 `6.7 MiB` 純 Rust 安全帶**（**體積小 17 倍**、`4.6 MiB` 空閒記憶體、`+61 µs` p50）。執行 `magpie-rust setup` 即可接管 Claude Code / Codex / OpenCode / Gemini CLI，享有 `429`、`usage` 與 `pace` 路由、記憶體級隱私脫敏、費用統計、`5xx` 防重複計費與手機一鍵急停。

[![Stars](https://img.shields.io/github/stars/wnzai/magpie-rust?style=flat-square&color=2563EB&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust) [![Release](https://img.shields.io/github/v/release/wnzai/magpie-rust?style=flat-square&color=0B0B0E&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/releases/tag/v0.12.3) [![Downloads](https://img.shields.io/github/downloads/wnzai/magpie-rust/total?style=flat-square&color=0B0B0E&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/releases) [![Binary](https://img.shields.io/badge/binary-6.7%20MiB-2563EB?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.12.3.md) [![Idle RAM](https://img.shields.io/badge/idle%20RAM-4.6%20MiB-0B0B0E?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.5.0.md#local-verification) [![p50 Overhead](https://img.shields.io/badge/p50-+61%20%C2%B5s-10B981?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.5.0.md#local-verification) [![License MIT](https://img.shields.io/badge/license-MIT-0B0B0E?style=flat-square&labelColor=F8FAFC)](LICENSE) [![CI](https://img.shields.io/github/actions/workflow/status/wnzai/magpie-rust/ci.yml?branch=main&style=flat-square&label=CI&color=2563EB&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/actions/workflows/ci.yml)

**[🌐 官網](https://wnzai.github.io/magpie-rust/?lang=zh-TW)** · **[🕹️ 線上互動展示](https://wnzai.github.io/magpie-rust/?lang=zh-TW#live-demo)** · **[⬇️ macOS](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-desktop-macos-arm64.dmg)** · **[⬇️ Windows](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-desktop-windows-x64.msi)** · **[⬇️ Linux](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-desktop-linux-x64.AppImage)** · **[⬇️ Android](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-android-v0.12.3-vc37-release.apk)** · **[⭐ 點個 Star](https://github.com/wnzai/magpie-rust)**

**[免安裝體驗](https://wnzai.github.io/magpie-rust/#live-demo) · [首次使用與系統警告](docs/first-run.md#中文)**

```sh
brew install wnzai/tap/magpie-rust
# 或：curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.3/scripts/install.sh | sh -s -- v0.12.3
```

```sh
magpie-rust setup          # interactive wizard (provider, agent, up, smoke test)
magpie-rust import-magpie  # one-click migrate providers, key pools & quotaGroups
magpie-rust privacy on     # optional in-memory secret redaction
magpie-rust quota          # tokens, USD cost, live upstream quotaGroups & failovers
```

<a href="https://wnzai.github.io/magpie-rust/?lang=zh-TW#live-demo">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/demo-dark.gif" />
  <img src="docs/screenshots/demo-light.gif" width="900" alt="Magpie-Rust 互動舞台（模擬）：Agent 綁定 provider/model、路由組 429 自動切換、Profile 切換、配額條、迴圈攔截與手機 PAUSE 熔斷鍵。" />
</picture>
</a>

<sub>官網互動舞台的模擬展示（不連接本機，無真實付費呼叫）— <a href="https://wnzai.github.io/magpie-rust/?lang=zh-TW#live-demo">點擊在瀏覽器中親自體驗 ↗</a></sub>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/showcase-dark.svg" />
  <img src="assets/showcase-light.svg" alt="Agent → 127.0.0.1:8787 上的 magpie-rust → Provider 池（429 自動切換路由組、OpenAI ↔ Anthropic 橋接、手機熔斷）。" width="960" />
</picture>

</div>

### 為什麼選 Magpie-Rust

| 對比維度 | 🦀 **Magpie-Rust（`v0.12.3`）** | 🐦 **[Magpie](https://github.com/yetone/magpie)（`v0.1.7254`）** | 😵 **直連上游 / 手管 Key** |
| :--- | :--- | :--- | :--- |
| **訂閱登入（ChatGPT Pro / Claude Max）** | `auth import` + 訂閱透傳（同一 Agent 自己的訂閱照常用，疊加安全帶與 `429` 換 Key；出於服務條款不做跨 Agent 共享） | ✅ 跨 Agent 共享訂閱 | ❌ |
| **CLI 單一執行檔（macOS arm64）** | **`6.7 MiB`** 純 Rust（**縮小 17 倍**） | `111.1 MiB` Go 執行檔 | — |
| **桌面安裝檔（macOS）** | **`6.1 MiB`** Tauri 2 DMG（**縮小 7.4 倍**） | `44.5 MiB` DMG | — |
| **空閒 / 壓測後記憶體** | **`4.6 MiB`** 空閒 · **`5.6 MiB`** 壓測後 | Go 執行環境 + GUI | — |
| **閘道附加 p50 延遲** | **`+61 µs`** JSON · **`+91 µs`** SSE（Apple M5） | 本機 Go 代理一跳 | `0 µs` |
| **對齊 Magpie 指令寫法** | ✅ `claude`/`codex`/`opencode`/`gemini`、`group`、`save`/`use`、`quota` | ✅ 原生支援 | ❌ 手改多份設定 |
| **真實 Claude Code & Codex 0.179.0** | ✅ [`tests/clients.rs`](tests/clients.rs) 實測通過 | ✅ 原生支援 | 僅限原生協定 |
| **`429` 自動換號與跨協定橋接** | ✅ 自動跳轉 + fail-closed OpenAI ↔ Anthropic 橋接 | ✅ 內建 | ❌ 觸發 429 即停擺 |
| **`5xx` 防重複計費保護** | ✅ 預設安全（需 `Idempotency-Key` 或 `--failover-on-5xx`） | 一般重試 | ❌ 視用戶端而定 |
| **按任務防迴圈預算** | ✅ 本機 `HTTP 400` + 重複視窗攔截（`X-Magpie-Task-Id`） | ❌ 無內建 | ❌ 迴圈悄悄燒帳單 |
| **手機一鍵急停** | ✅ 區域網路 HTTPS PWA + `~80 KiB` 正式簽名 APK → `HTTP 503` | ❌ 無內建 | ❌ 無法遠端熔斷 |
| **設定逐位元組還原** | ✅ 無損 `.magpie-rust.bak` | 覆寫設定 | ❌ 需手動備份 |
| **隱私脫敏** | ✅ `magpie-rust privacy on`（穩定佔位符、JSON/SSE/跨協定還原、僅存記憶體） | ✅ 內建 | ❌ 原文直傳上游 |
| **費用統計** | ✅ 內建標價表 + `price set` 覆蓋，`quota` 按維度彙總費用 | ✅ 內建 | ❌ 自行核對帳單 |
| **`usage` 路由** | ✅ `failover` / `round-robin` / `usage`（用量最少優先） | ✅ 內建 | ❌ 手動切換 |
| **區域網路共享 + 每呼叫方限額** | ✅ `magpie-rust share on` + `key add`（SHA-256 雜湊、日 token / 月費用限額 → `429`、`/api/status` 驗證） | ✅ 內建 | ❌ 只能直接分發原始 Key |
| **`pace` 路由** | ✅ `routing=pace`（依 `剩餘額度 / 距重置時間` 分配，搭配 `--quota-limit` / `--quota-reset`） | ✅ 內建 | ❌ 手動切換 |
| **適用族群（Who it's for）** | 用 API Key / coding plan（GLM、Kimi、DeepSeek）/ 本機模型、需要防 429 與防燒帳單安全帶的用戶 | 想聚合已登入 ChatGPT Pro / Claude Max / Copilot 訂閱的用戶 | 單一 Key、低頻手動呼叫 |

<sub>**可復現數據出處：** 執行檔與安裝檔體積來自 `gh release view v0.12.3` 與 `gh api repos/yetone/magpie/releases/latest`（`v0.1.7254`）；延遲與記憶體來自 Apple M5 上 `v0.5.0` 本機 mock 基準（`cargo run --release --locked --example overhead -- target/release/magpie-rust`）。</sub>

> **適用範圍與訂閱透傳：** 專為 API Key、按 Key 計費的 coding plan（GLM、Kimi、DeepSeek 等）與本機模型打造，同時支援**同 Agent 訂閱透傳**（`magpie-rust claude passthrough`：原樣透傳自己的訂閱請求，疊加防迴圈預算、手機急停與可選 `429` 換 API Key）
>
> 用 `magpie-rust auth import codex` 匯入已登入的 CLI 憑證（也支援 `claude` 或 `gemini`）。匯入的權杖儲存在 `~/.config/magpie-rust/magpie.json`（Unix 權限 0600），用 `magpie-rust auth status` 查看狀態。依帳號可用模型選擇，例如 `magpie-rust codex codex-oauth/gpt-5.6-luna`。

### 一行指令安裝

```sh
brew install wnzai/tap/magpie-rust
# 或：curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh
# 新增帳號（金鑰只放在環境變數裡）
magpie-rust provider add anthropic --api-key-env ANTHROPIC_API_KEY
magpie-rust provider add openai --api-key-env OPENAI_API_KEY
magpie-rust provider add deepseek --api-key-env DEEPSEEK_API_KEY
# 跨方案建一個故障轉移組
magpie-rust group add opus-pool models=anthropic/claude-opus-5-5,openai/gpt-5.5,deepseek/deepseek-v4 routing=failover
# 綁定 Agent，再儲存成場景
magpie-rust claude group/opus-pool
magpie-rust codex deepseek/deepseek-v4
magpie-rust save work && magpie-rust use work
# 啟動、自檢、查看用量台帳
magpie-rust up && magpie-rust doctor && magpie-rust quota
```

支援 macOS arm64 / Linux x86_64。腳本先驗證 `.sha256`，再把 `magpie-rust`安裝到 `~/.local/bin`。Windows 請在 Releases 下載 `.zip`。

### 🤖 或者，讓 AI Agent 替你裝

> 從 github.com/wnzai/magpie-rust 安裝 magpie-rust（透過 `brew install wnzai/tap/magpie-rust` 或驗證 checksum 的安裝腳本），用 `magpie-rust provider add` 新增我的 Provider，建立一個故障轉移組，用 `magpie-rust claude group/<name>` 綁定我的 Agent，執行 `magpie-rust up` 和 `magpie-rust doctor`，最後在不產生付費請求的前提下顯示 `magpie-rust quota`。

### 下載（v0.12.3）

| macOS | Windows | Linux | Android 熔斷端 |
| :---: | :---: | :---: | :---: |
| [`.dmg` arm64](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-desktop-macos-arm64.dmg) | [`.msi`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-desktop-windows-x64.msi) · [`.exe`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-desktop-windows-x64.exe) | [`.AppImage`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-desktop-linux-x64.AppImage) · [`.deb`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-desktop-linux-x64.deb) | [`.apk`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-android-v0.12.3-vc37-release.apk) |
| [CLI `.tar.gz`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-macos-arm64.tar.gz) | [CLI `.zip`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-windows-x86_64.zip) | [CLI `.tar.gz`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/magpie-rust-linux-x86_64.tar.gz) | [`SHA256SUMS.txt`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.3/SHA256SUMS.txt) |

> [!TIP]
> **macOS 桌面端免隔離一鍵安裝（雙擊即開，無需右鍵）：** `curl` 下載不帶瀏覽器 quarantine 屬性：
> ```sh
> curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.3/scripts/install.sh | sh -s -- --desktop v0.12.3
> ```
> 如果你是從瀏覽器下載的 `.dmg`（已做 ad-hoc 簽署，`codesign --verify --deep --strict` 通過，未經 Apple 公證）：**macOS 15+** 請先開啟一次，再到 **系統設定 → 隱私權與安全性 → 強制打開**（macOS 11–14 可右鍵 → 開啟）。

> [!NOTE]
> **誠實說明：** 官網舞台、GIF 與截圖均為模擬或 mock 資料，不會連接你的電腦。開銷數據來自 v0.5.0 本機 mock 基線。舊版 `MAGPIE_RUST_*`、`X-Magpie-Task-Id`、`.magpie-rust.bak` 與 `magpie-rust` 別名均保持相容。

## 為什麼比 [Magpie](https://github.com/yetone/magpie) 做得更少？

Magpie-Rust 原樣轉送模型名稱和 /v1/models，不維護容易失去同步的目錄，也不內建外掛市集、MCP Hub 或自動分類器。預設只需一個 API，需要時再依協定分流。

桌面版與 CLI 共用連線設定。請先關閉用戶端。連接時將各檔案備份為 .magpie-rust.bak 並寫入 .magpie-rust.json 標記。中斷時會還原原始內容或刪除新建的檔案。若另有修改，請先手動合併。doctor 檢查連接埠、TCP 延遲與連線設定。可用 --home DIR 隔離環境。

```sh
magpie-rust init --upstream http://127.0.0.1:8080
magpie-rust connect all
magpie-rust doctor
magpie-rust serve --anthropic-upstream http://127.0.0.1:8081 --openai-upstream http://127.0.0.1:8082 --fallback http://127.0.0.1:8083,http://127.0.0.1:8084
```

`magpie-rust connect <claude|codex|opencode|all>` · `magpie-rust disconnect <claude|codex|opencode|all>` · `magpie-rust doctor --home DIR`

| CLI | 環境變數 | API |
| --- | --- | --- |
| `--anthropic-upstream` | `MAGPIE_RUST_ANTHROPIC_UPSTREAM` | /v1/messages |
| `--openai-upstream` | `MAGPIE_RUST_OPENAI_UPSTREAM` | /v1/responses · /v1/responses/* · /v1/chat/completions · /v1/models |
| `--fallback` | `MAGPIE_RUST_FALLBACK_UPSTREAMS` | URL,URL |
| `--anthropic-api-key` | `MAGPIE_RUST_ANTHROPIC_API_KEY` | 僅用於轉送至 Anthropic 的獨立金鑰（僅限 CLI/環境變數，不寫入 `magpie-rust.env`） |
| `--openai-api-key` | `MAGPIE_RUST_OPENAI_API_KEY` | 僅用於轉送至 OpenAI 的獨立金鑰（僅限 CLI/環境變數，不寫入 `magpie-rust.env`） |
| `--shared-idempotency` | `MAGPIE_RUST_SHARED_IDEMPOTENCY` | 允許攜帶非空 `Idempotency-Key` 的 POST 請求在故障時安全切換 |

僅在連線失敗、逾時、HTTP 429/5xx 或明確指出額度用盡（402/422）時依序切換。串流開始後或 HTTP 200 空回應絕不切換。逾時時原伺服器仍可能已處理請求。 **只設定可信任的網址。每次嘗試都會轉送原始請求本文及 Authorization 或 x-api-key。無遙測。** POST 送出後須啟用 --shared-idempotency，且可信上游共用 Idempotency-Key 去重才能切換。

`GET /api/status` → `upstreams`, `current_upstream`, `failover_count`, `failovers` · [CLI / Desktop](docs/architecture.md) · [v0.12.3 發行說明](docs/releases/v0.12.3.md)（雙向 Chat ↔ Messages 與無狀態 Responses 橋接、SSE 檢查、503 安全切換與正式簽署 Android APK）

另外還回傳帳號池欄位：`providers`（名稱、協定、模型、優先順序、`enabled`、`api_key_source`，不含金鑰本身）、`groups`（策略與有序 `provider/model` 目標）、`profiles` 與 `active_profile`、`agent_routes`（Agent → `provider/model` 或 `group/name`）、`gate`（手機熔斷狀態）以及 `usage_ledger`（按 Provider / 路由組 / Agent 統計的請求數、429/503 次數、故障轉移與 Token）。`/api/status` 作為別名保留。




> Magpie-Rust 統計的是**請求本文位元組數**，以及上游主動報告的模型 token。這些都是用於護欄的用量估算，不是真實帳單，也不代表費用。

重新啟動會清空記憶體，最多 4096 個任務及 4096 個有效摘要。無內建驗證或負載平衡。

<a id="start"></a>

## 安裝

需要 Rust 工具鏈（MSRV 1.88+）和 Cargo。

```sh
git clone https://github.com/wnzai/magpie-rust.git && cd magpie-rust
cargo build --release --locked
```

也可以直接用 `cargo install --path . --locked`，把執行檔裝到 `~/.cargo/bin`。

Linux x86_64 和 macOS arm64 可以安裝 [GitHub Release](https://github.com/wnzai/magpie-rust/releases) 預編譯版本，腳本會驗證 `.sha256` 後裝到 `~/.local/bin`：

```sh
curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh             # 最新版本
curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.3/scripts/install.sh | sh -s -- v0.12.3  # 指定版本
```

如果提示 `~/.local/bin` 不在 `PATH` 中，按提示執行那行 `export PATH=...`。

Docker Compose 只在主機回送位址 `127.0.0.1:8787` 上釋出埠：

```sh
MAGPIE_RUST_UPSTREAM=http://upstream.example.invalid:8080 docker compose up --build
curl --fail http://127.0.0.1:8787/healthz
```

更多預編譯安裝、容器和健康檢查細節見[部署說明](docs/deployment.md)，各平臺的驗證範圍見[支援矩陣](docs/support-matrix.md)。

## 桌面 App

Magpie-Rust 桌面版（`app/`，Tauri 2）包裝同一個 `magpie-rust` 執行檔：一鍵啟動和停止閘道，像 `magpie-rust init` 一樣寫設定，為 Claude Code、Codex、OpenCode 顯示可複製的連線指令，並可修改預算和重複偵測時間範圍。儀表板每秒讀取閘道本機的 `GET /api/status`，顯示各任務的預算進度條、上游連通性、p50/p99 延遲，以及最近請求（被攔下的標紅並顯示原因）。亮暗主題和介面語言跟隨系統（支援八種語言，可在頂欄手動切換）。

<table><tr>
<td width="78%"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dashboard-zh-dark.png" />
  <img src="docs/screenshots/app-dashboard-zh-light.png" alt="Magpie-Rust 桌面版 v0.12.3 真實介面（以模擬狀態資料渲染，並非真實付費呼叫）：可逆的用戶端接線、容錯移轉紀錄、依任務預算與本機攔截的請求。" width="100%" />
</picture></td>
<td width="22%"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/phone-dark.png" />
  <img src="docs/screenshots/phone-light.png" alt="手機熔斷端：從手機一鍵暫停新請求（mock.local）" width="100%" />
</picture></td>
</tr></table>

<sub>Magpie-Rust 桌面版 v0.12.3 真實介面（以模擬狀態資料渲染，並非真實付費呼叫）：可逆的用戶端接線、容錯移轉紀錄、依任務預算與本機攔截的請求。</sub>

[Magpie-Rust Desktop v0.12.3](https://github.com/wnzai/magpie-rust/releases/tag/v0.12.3) · macOS arm64 (`.dmg`) · Windows x64 (`.msi`, `.exe`) · Linux x64 (`.AppImage`, `.deb`)

安裝檔未經簽署，macOS Gatekeeper 和 Windows SmartScreen 可能會顯示警告。本機建置：

```sh
cargo build --release --locked
mkdir -p app/src-tauri/binaries
cp target/release/magpie-rust "app/src-tauri/binaries/magpie-rust-$(rustc -vV | sed -n 's/host: //p')"
cd app && npm ci && npx tauri build
```

`npm test`（vitest）和 `npm run screenshots`（無介面 Chrome，接 mock 狀態資料）不開啟視窗即可測試介面；`app/src-tauri` 下的 `cargo test` 會驅動真實執行檔完成 init、啟動、讀取狀態、停止。

### 狀態介面

`GET /api/status` 只回應來自回送位址且 `Host` 為本機的請求（其他請求返回 `403`，也能擋住 DNS rebinding 網頁）。返回欄位：`version`、`uptime_s`、`config`（監聽位址、上游和全部預算參數）、`upstream`（每 10 秒 TCP 探測一次的 `reachable`、`target`、`connect_ms`、`error`）、`latency`（已轉發請求的 `samples`、`p50_ms`、`p99_ms`）、`tasks`（按任務識別碼列出 `requests` 和 `input_bytes` 的 `used` / `limit` / `remaining`，以及 `output_bytes` 和 `model_tokens`）、`recent_requests`（最近 200 條：`method`、不含查詢字串的 `path`、`status`、`duration_ms`、`blocked`、`reason`、`task`）。不包含任何 API key、請求本文、查詢字串或模型文字。

## 最小命令

```sh
magpie-rust init --upstream http://127.0.0.1:8080   # 寫入 ~/.config/magpie-rust/magpie-rust.env 和 Codex、OpenCode 設定
magpie-rust serve                                   # 監聽 http://127.0.0.1:8787
```

把用戶端的 base URL 指向 `http://127.0.0.1:8787`（Codex 和 OpenCode 用 `http://127.0.0.1:8787/v1`）。三種用戶端的具體設定見 [連接用戶端](#clients)。上游網址不要帶 `/v1`，用戶端路徑和查詢字串會接在上游基底網址之後。

<a id="clients"></a>

## 連接用戶端

只設定可信任的網址。每次嘗試都會轉送原始請求本文及 Authorization 或 x-api-key。無遙測。

**Claude Code** (Anthropic Messages API, `x-api-key`)

```sh
export ANTHROPIC_BASE_URL=http://127.0.0.1:8787
export ANTHROPIC_API_KEY=sk-ant-...        # sent as x-api-key
claude
```

**Codex** (OpenAI Responses API, `Authorization: Bearer`)

將 `magpie-rust init` 生成的設定複製到 Codex 目錄。

```sh
cp ~/.config/magpie-rust/codex.config.toml "${CODEX_HOME:-$HOME/.codex}/magpie-rust.config.toml"
export OPENAI_API_KEY=sk-...
codex --profile magpie-rust
```

`codex.config.toml` 的內容如下。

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

也可以把以下 `provider.magpie-rust` 合併到專案的 `opencode.json`。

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

透過 `magpie-rust init --model <name>` 為 Codex 和 OpenCode 選擇上游支援的模型。2026-12-22 已用 Claude Code 2.1.332、codex-cli 0.179.0、opencode 1.19.6 分別透過本地 mock 完成含工具呼叫的流式對話，見 [請求回放](tests/clients.rs)。

| 用戶端 | 設定任務請求頭 |
| --- | --- |
| Claude Code | `export ANTHROPIC_CUSTOM_HEADERS='X-Magpie-Task-Id: refactor-42'` |
| Codex | `[model_providers.magpie-rust]`: `http_headers = { "X-Magpie-Task-Id" = "refactor-42" }` |
| OpenCode | `provider.magpie-rust.options`: `"headers": { "X-Magpie-Task-Id": "refactor-42" }` |

## 設定示例

參數優先順序為 CLI 參數、`MAGPIE_RUST_*` 環境變數、設定檔（`$MAGPIE_RUST_CONFIG`，預設 `~/.config/magpie-rust/magpie-rust.env`）：

```sh
export MAGPIE_RUST_UPSTREAM=http://127.0.0.1:8080
export MAGPIE_RUST_LISTEN=127.0.0.1:8787
export MAGPIE_RUST_MAX_TASK_REQUESTS=16
export MAGPIE_RUST_DUPLICATE_WINDOW_MS=2000
magpie-rust serve
```

| CLI 參數 | 環境變數 | 預設值 |
| --- | --- | --- |
| `--listen` | `MAGPIE_RUST_LISTEN` | `127.0.0.1:8787` |
| `--upstream` | `MAGPIE_RUST_UPSTREAM` | 必填 |
| `--max-request-bytes` | `MAGPIE_RUST_MAX_REQUEST_BYTES` | 1,048,576 |
| `--max-task-requests` | `MAGPIE_RUST_MAX_TASK_REQUESTS` | 32 |
| `--max-task-input-bytes` | `MAGPIE_RUST_MAX_TASK_INPUT_BYTES` | 8,388,608 |
| `--duplicate-window-ms` | `MAGPIE_RUST_DUPLICATE_WINDOW_MS` | 2,000（0 表示關閉） |
| `--max-identical-requests` | `MAGPIE_RUST_MAX_IDENTICAL_REQUESTS` | 3 |
| `--max-attempts` | `MAGPIE_RUST_MAX_ATTEMPTS` | 1 |
| `--retries` | `MAGPIE_RUST_RETRIES` | 0 |

任務級預算需要請求帶上 `X-Magpie-Task-Id`。識別碼由 1 到 64 個 ASCII 字母、數字、點、連字元或下劃線組成，無效識別碼返回 400。

```sh
curl -s http://127.0.0.1:8787/v1/chat/completions \
  -H "Authorization: Bearer $YOUR_KEY" \
  -H "X-Magpie-Task-Id: refactor-42" \
  -H "Content-Type: application/json" \
  -d '{"model":"local","messages":[{"role":"user","content":"hi"}]}'
```

## 預設本機繫結

預設監聽 `127.0.0.1:8787`，只接受本機連線。埠被佔用時會提示改用 `--listen`；傳 `--listen 127.0.0.1:0` 可讓系統分配埠。如需監聽其他地址，必須顯式設定 `--listen`。閘道本身沒有身分驗證，繫結到非回送位址前請自行評估風險。

## 隱私邊界

- Magpie-Rust 不讀取金鑰檔案。`Authorization` 或 `x-api-key` 由用戶端請求頭傳入，並原樣轉發給上游。
- stderr 日誌只記錄時間、路徑、狀態碼、估算位元組、嘗試次數、錯誤原因和回應用量，不記錄查詢字串、請求本文、`Authorization`、`x-api-key`、原始任務識別碼和模型文字。
- 任務與用戶端認證資訊（`Authorization` 和 `x-api-key`）繫結隔離，回應統計用程序內編號關聯任務。
- 閘道只向 `--upstream` 指定的地址發請求，沒有遙測，也沒有其他外部連線。

## 行為說明

- **單請求預算**：按請求本文位元組計量。正常轉發的回應帶 `x-magpie-estimate-bytes` 和 `x-magpie-limit-bytes`。超限返回 400 和 `x-should-retry: false`，錯誤 JSON 含可讀的 `error.message`（說明該調哪個參數）以及 `reason`、`estimate`、`limit` 和 `unit`。返回 400 而不是 429，是因為 Claude Code、Codex 和 OpenCode 會把 429 當作上游限流反覆重試或隱藏原因。沒有 Content-Length 時，拒絕回應裡的位元組估算是已知下界。
- **任務預算**：同一任務的併發請求共用累計請求次數和請求本文位元組額度。額度在連線上游前扣除，連線失敗後不退回。被預算或重複檢測拒絕的請求不計入額度。超限時 `reason` 為 `task_requests_exceeded` 或 `task_input_bytes_exceeded`。
- **重複阻斷**：摘要由方法、路徑與查詢字串、用戶端認證資訊（`Authorization` 和 `x-api-key`）、任務身份和原始請求本文組成。視窗從首次收到該摘要時起算，達到 `--max-identical-requests` 後返回 400（`duplicate_request`）。最多跟蹤 4096 個活躍摘要，容量用盡時返回 `duplicate_tracker_capacity`。
- **重試**：只有上游連線失敗會重試，次數同時受 `--max-attempts` 和 `1 + --retries` 約束，耗盡後返回帶計數的 502。最终最後上游的 HTTP 錯誤碼和回應體原樣轉發。
- **SSE 保護**：逐事件轉發，保留原始位元組順序。如果某個 choice 以 `tool_calls` 結束但沒有可用的工具增量，閘道會丟棄該結束事件，並以回應體錯誤中斷連線（`empty_tool_calls`）。上游中途斷開也會以回應體錯誤傳給用戶端。串流開始後不再重試。
- **用量統計**：stderr 的 `response_usage` 事件記錄寫出的回應體位元組數、回應是否完整、上游報告的 token，以及任務累計值。缺失欄位記為 `null`。輸出位元組和 token 只做統計，不參與額度判斷。

## 當前限制

- 所有狀態只存在程序記憶體中，重啟即清零。最多接納 4096 個任務。
- 預算單位是請求本文位元組，不是 token，也不是金額。
- JSON 用量解析最多檢查 1 MiB 未壓縮回應體。SSE 要求未壓縮，且單一事件不超過 1 MiB，壓縮的 SSE 會返回 `unsupported_sse_encoding`。
- 重新啟動會清空記憶體，最多 4096 個任務及 4096 個有效摘要。無內建驗證或負載平衡。
- 不是 Magpie 的完整替代品。

<a id="help"></a>

## 故障排查

| stderr / HTTP | 原因和處理方法 |
| --- | --- |
| `magpie-rust: no upstream configured. Run magpie-rust init --upstream <URL> ...` | 未指定上游。執行 `magpie-rust init --upstream <URL>` 或設定 `MAGPIE_RUST_UPSTREAM`。 |
| `magpie-rust: 127.0.0.1:8787 is already in use, probably by another magpie-rust ...` | 連接埠被佔用。停止其他程序，或使用 `--listen 127.0.0.1:<port>` 並更新用戶端地址。 |
| `drop the trailing /v1: clients already send /v1/... paths` | 刪除上游地址末尾的 `/v1`。 |
| stderr `upstream_unreachable` at start; client shows `502 Magpie-Rust: could not connect to the upstream ...` | 啟動上游或修正 `--upstream`，需要重試時使用 `--retries 2 --max-attempts 3`。 |
| `400 Magpie-Rust: request body is N bytes, over the per-request limit of 1048576 ...` | 壓縮會話或調高 `--max-request-bytes`（最高 64 MiB）。Claude Code 首輪就約 90 KB。 |
| `400 Magpie-Rust: this task already used its 32 requests ...` / `... over its limit of ...` | 更換 `X-Magpie-Task-Id`，或調高 `--max-task-requests` / `--max-task-input-bytes`。 |
| `400 Magpie-Rust: identical request #4 inside the duplicate window ...` | 2 秒內提交了 4 次相同請求。檢查重試迴圈，調高 `--max-identical-requests` 或用 `--duplicate-window-ms 0` 關閉檢測。 |
| `400 Magpie-Rust: X-Magpie-Task-Id must be sent once, as 1-64 characters ...` | 檢查任務識別碼是否合法，確保請求頭只傳送一次。 |

<a id="performance"></a>

## 閘道額外負擔

在 Apple M5（10 核）、macOS 26.5 上，用 release 建置對本程序內立即回應的 mock 上游實測，每個請求帶 4 KiB 請求本文和 `x-api-key`。流式回覆是 22 個逐塊傳送的 Anthropic 風格 SSE 事件。“直連”指同一用戶端不經 Magpie-Rust 直接請求 mock，取三次執行的中位數：

**v0.4.x · 2026-12-22** · [v0.12.3 ↗](docs/releases/v0.12.3.md#local-verification)

| 場景 | 直連 p50 | 經 Magpie-Rust p50 | 直連 p99 | 經 Magpie-Rust p99 | 直連吞吐 | 經 Magpie-Rust 吞吐 |
| --- | --- | --- | --- | --- | --- | --- |
| 非流式 JSON | 35 µs | 87 µs（+51 µs） | 67 µs | 108 µs（+41 µs） | 39,300 req/s | 15,300 req/s |
| 流式 SSE | 201 µs | 285 µs（+82 µs） | 258 µs | 329 µs（+69 µs） | 23,000 req/s | 7,400 req/s |

延遲是 200 次預熱後的 2,000 次序列請求，使用預設參數。吞吐是 32 個併發連線持續 5 秒，並設 `--duplicate-window-ms 0`，因為預設的重複追蹤器在 2 秒視窗內最多記錄 4,096 個不同請求本文，每秒新請求超過約 2,000 個時會返回 `duplicate_tracker_capacity`。Magpie-Rust 常駐記憶體空閒時 4.6 MiB，壓測後 5.6 MiB。

復現：

```sh
cargo build --release --locked
cargo run --release --locked --example overhead -- target/release/magpie-rust
```

## 測試

```sh
cargo test --offline --locked
```

`tests/gateway.rs` 中的整合測試只連線本機 mock 上游。依賴下載後，測試不需要網際網路或模型。

## 官網

靜態官網在 [`site/`](site/index.html)，使用內嵌 CSS 和[本地語言包](site/languages.js)，不載入外部字型或第三方腳本。[Pages workflow](.github/workflows/pages.yml) 會連同 logo、favicon、hero、終端機示範、桌面端截圖和 [`assets/social-preview.png`](assets/social-preview.png) 一起釋出。

[Image 2.5](assets) · [`brand/`](assets/brand) · `social-preview.png` · `demo-light.gif` · `demo-dark.gif`

## 常見問題（FAQ）

<details>
<summary><strong>接入後會改壞我的 Claude Code / Codex / OpenCode 原設定嗎？如何一鍵無損還原？</strong></summary>

不會。`magpie-rust connect` 在修改任何設定檔前都會先寫入無損的 `.magpie-rust.bak` 備份，並建立 `.magpie-rust.json` 標記（接入前請先關閉對應的用戶端）。執行 `magpie-rust disconnect all` 即可逐位元組還原原始設定，或直接刪除本次新建的檔案。若接入後你又手動編輯了該檔案，Magpie-Rust 會主動提醒而不會覆寫你的修改。

</details>

<details>
<summary><strong>OpenAI ↔ Anthropic 跨協定橋接或 503 容錯移轉會混用、外洩 API Key 嗎？</strong></summary>

絕不會。同協定透傳會把原始 `Authorization` 或 `x-api-key` 原樣送往對應上游；跨協定橋接（`/bridge/v1/*`）與跨協定 `503` 切換**絕不**把一家廠商的憑證轉送給另一家廠商，必須透過 CLI 參數或環境變數明確提供獨立的 `--anthropic-api-key`（`MAGPIE_RUST_ANTHROPIC_API_KEY`）或 `--openai-api-key`（`MAGPIE_RUST_OPENAI_API_KEY`）。獨立金鑰不會寫入 `magpie-rust.env`，也不會出現在 `/api/status` 或 stderr 日誌中。

</details>

<details>
<summary><strong>手機熔斷開關需要雲端伺服器或帳號嗎？</strong></summary>

不需要，完全在區域網路內運作。搭配的 `companion.py` 僅於本機區網提供 HTTPS（`:9443`）服務，透過手機信任的本機憑證與 120 秒一次性 QR 碼或連結配對（24 小時 `HttpOnly` 工作階段，手機端不儲存任何模型 API Key）。閘道本體始終監聽 `127.0.0.1:8787`，且手機端預設唯讀，只有在明確指定 `--control-dir` 時才啟用暫停與恢復控制。

</details>

<details>
<summary><strong>與 Magpie 相比，為什麼只做精簡核心？</strong></summary>

Magpie-Rust 專注於打造一把 `6.7 MiB` 的純 Rust 本機護欄（閒置記憶體 `4.6 MiB`、JSON `+61 µs` p50），原樣轉送上游模型 ID 與 `/v1/models`，刻意省去容易失步的模型目錄、外掛市集、MCP Hub 與自動分類器，讓維護成本降到最低，專心做好迴圈攔截、任務預算、可逆接線、fail-closed 雙向橋接與手機一鍵熔斷。

</details>

<details>
<summary><strong>為什麼本機攔截回傳 HTTP 400 而不是 429？</strong></summary>

因為 Claude Code、Codex 與 OpenCode 會將 `429` 視為上游限流而反覆重試或隱藏原因；回傳 `400` 搭配 `x-should-retry: false` 能讓用戶端立刻停止並直接顯示可調整的參數名稱。CLI 執行檔（`magpie-rust`）、設定目錄（`~/.config/magpie-rust/`）與 `.magpie-rust.bak` 備份副檔名已全面統一，首次執行自動遷移舊版設定。

</details>

## 文件導覽

| 文件 | 說明 |
| --- | --- |
| [發行說明（`v0.12.3`）](docs/releases/v0.12.3.md) | 雙向協定橋接、Responses SSE 驗證、503 安全切換與正式簽章 Android APK |
| [變更紀錄（CHANGELOG）](CHANGELOG.md) | 各版本完整更新歷程 |
| [架構說明](docs/architecture.md) | 請求流程、護欄機制、橋接邊界與暫停門控設計 |
| [部署指南](docs/deployment.md) | 預編譯安裝、Docker Compose、健康檢查與隔離參數 |
| [支援矩陣](docs/support-matrix.md) | 已驗證平台、用戶端版本與功能涵蓋範圍 |
| [Android 簽章說明](mobile/android/SIGNING.md) | 離線發佈簽章、固定憑證指紋與雜湊驗證步驟 |
| [安全政策](SECURITY.md) | 威脅模型、憑證邊界與漏洞回報方式 |
| [貢獻指南](CONTRIBUTING.md) | 開發流程、程式風格與 PR 檢查清單 |

## 歡迎貢獻與社群

非常歡迎提交 PR——不論是新增更多 AI 寫程式用戶端的一鍵接線支援、補齊跨協定轉換與 SSE 邊界測試，或改善 8 語文件。

送出 PR 前，請先在本機執行驗證指令：

```sh
cargo fmt --check && cargo test --locked
```

- 歡迎到 [GitHub Discussions](https://github.com/wnzai/magpie-rust/discussions) 分享設定與討論使用經驗。
- 回報問題或提出功能建議請前往 [GitHub Issues](https://github.com/wnzai/magpie-rust/issues)。
- 詳細協作方式請參閱 [`CONTRIBUTING.md`](CONTRIBUTING.md)。

## 相關專案與致謝上游

> **致謝上游：** 衷心感謝 [@yetone](https://github.com/yetone) 與 5.1 萬星專案 **[yetone/magpie](https://github.com/yetone/magpie)** 開創多方案統一帳號池體驗。Magpie-Rust 是獨立的純 Rust 重寫版本，體積縮小 17 倍（`6.7 MiB`），並新增 `5xx` 防重複計費、按任務防迴圈預算與手機一鍵急停。

更多由 [@wnzai](https://github.com/wnzai) 開源的 Rust 與 AI Agent 工具：

- **[UnRattle](https://github.com/wnzai/unrattle)**（[unrattle.online](https://unrattle.online/)）— 將 Anthropic Rattle 語言（`.rt`）毫秒級轉換為標準 Rust Cargo 專案（瀏覽器免安裝 WASM + 離線 CLI）。
- **[Curtain](https://github.com/wnzai/curtain)** — 看清並遮蔽電腦操控 Agent 在你 Mac 螢幕上看到的內容（Skydive / Claude Computer Use 本機稽核與打碼防護層）。
- **[Parachute](https://github.com/wnzai/parachute)** — 傳給 AI 前在本機為隱私文字與截圖自動打碼，並掃描網頁隱藏指令。
- **[PortaPlug](https://github.com/wnzai/portaplug)** — 將 OpenAI/Codex 外掛無縫轉換並執行於 Claude Code / Cursor / OpenCode。

社群友站 · [LINUX DO](https://linux.do/)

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

### **覺得實用，順手點個 ⭐ Star 支持一下！**

[![Star Magpie-Rust](https://img.shields.io/github/stars/wnzai/magpie-rust?style=for-the-badge&color=2563EB&labelColor=0B0B0E&label=Star%20Magpie-Rust)](https://github.com/wnzai/magpie-rust)

<sub>MIT 授權 · 純 Rust · 零遙測 · 獨立開源專案，與 yetone/magpie 無隸屬關係 · 由 <a href="https://github.com/wnzai">@wnzai</a> 維護</sub>

</div>

## 授權條款

[MIT](LICENSE)
