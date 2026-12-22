<div align="center">

<img src="assets/logo-mark.svg" width="72" alt="Kestrel" />

# Kestrel

**專為 Claude Code、OpenAI Codex、OpenCode 打造的超輕 Rust 本機閘道 — [Magpie](https://github.com/yetone/magpie) 的輕量化單一執行檔替代方案。**

`3.90 MiB` 單一執行檔 · `3.8 MiB` 閒置記憶體 · JSON `+61 µs` / SSE `+91 µs` p50 *（v0.5.0 本機 mock 實測基準）* · 零模型目錄漂移 · 零遙測

[**官方網站**](https://wnzai.github.io/kestrel/) · [下載 Mac (.dmg)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-macos-arm64.dmg) · [Windows (.msi)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-windows-x64.msi) · [Linux (.AppImage)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-linux-x64.AppImage) · [Android (.apk)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-android-v0.6.0-vc9-release.apk) · [v0.6.0 發行說明](docs/releases/v0.6.0.md) · [線上暫停模擬](https://wnzai.github.io/kestrel/?lang=zh-TW#live-demo)

[![Release v0.6.0](https://img.shields.io/badge/release-v0.6.0-0969da?style=flat-square)](https://github.com/wnzai/kestrel/releases/tag/v0.6.0) [![CI](https://github.com/wnzai/kestrel/actions/workflows/ci.yml/badge.svg)](https://github.com/wnzai/kestrel/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-57606a?style=flat-square)](LICENSE) [![GitHub Stars](https://img.shields.io/github/stars/wnzai/kestrel?style=flat-square)](https://github.com/wnzai/kestrel/stargazers)

[English](README.md) · [简体中文](README.zh-CN.md) · **繁體中文** · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [Français](README.fr.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dashboard-zh-dark.png" />
  <img src="docs/screenshots/app-dashboard-zh-light.png" alt="Kestrel 桌面版 v0.6.0 真實介面：顯示 Claude Code、Codex 與 OpenCode 可還原接入按鈕、容錯移轉紀錄、各任務請求與位元組預算，以及已轉送與本機攔截的請求。" width="960" />
</picture>

<sub>Kestrel 桌面版 v0.6.0 真實介面實拍（亮／暗主題，以本機 mock 狀態資料繪製，非付費上游實跑）。同畫面呈現 Claude Code／Codex／OpenCode 可還原接入與中斷、任務預算進度及本機攔截的重複／超限請求。</sub>

</div>

### 核心亮點一覽

專為同時使用 **Claude Code**、**OpenAI Codex**、**OpenCode** 對接自有上游或備用 API，希望在本機加上預算護欄、又不想維護重型代理堆疊的開發者設計：

- **OpenAI ↔ Anthropic 雙向協定轉換：** 標準同協定路徑原樣透傳；明確的 `/bridge/v1/*` 路由支援 Anthropic Messages ↔ OpenAI Chat Completions 與無狀態 OpenAI Responses → Anthropic Messages（JSON 與 SSE，fail-closed，嚴格隔離廠商憑證）。
- **依任務預算與死迴圈重複攔截：** 依單請求本文位元組、`X-Kestrel-Task-Id` 累計請求數／位元組與重複時間視窗，直接在本機攔截失控迴圈（回傳 `HTTP 400` + `x-should-retry: false`），避免燒光額度。
- **安全冪等 503 自動容錯移轉：** 支援依序備用與選用跨協定 `503` 切換，僅於設定獨立目標 API key、啟用 `--shared-idempotency` 且攜帶非空 `Idempotency-Key` 時觸發，串流開始後絕不重送。
- **一鍵無損接線／還原（`.kestrel.bak`）：** 將 Claude Code、Codex、OpenCode 統一接入 `127.0.0.1:8787`，自動備份為 `.kestrel.bak`，隨時可用 `kestrel disconnect` 逐位元組還原。
- **桌面系統匣 + 手機遠端一鍵熔斷：** Tauri 2 桌面端與系統匣常駐，搭配區域網路 HTTPS PWA 與離線正式簽署 Android APK（`v0.6.0`），一鍵暫停新請求（`HTTP 503`）且不中斷進行中的任務。

### 架構一覽

```mermaid
flowchart LR
    Clients["Claude Code / OpenAI Codex / OpenCode"] -->|"127.0.0.1:8787"| Gateway["Kestrel 本機閘道 (127.0.0.1:8787：預算限流 + 重複攔截 + 雙向協定轉換)"]
    Gateway -->|"透傳 / 橋接 / 安全 503 容錯移轉"| Upstream["主 / 備上游 API"]
    Control["桌面系統匣 / Android 手機遠端暫停熔斷"] -.->|"暫停 / 恢復閘控"| Gateway
```

### 橫向對比

| 對比維度 | 手動分別改三套用戶端設定 | 重型代理 / [Magpie](https://github.com/yetone/magpie) | Kestrel（本機 Rust 閘道） |
| --- | --- | --- | --- |
| **體積與單一執行檔** | 無額外程式（散落 3 份設定檔） | 多功能代理堆疊（模型目錄、外掛 / MCP Hub 等） | **單一 Rust 執行檔（`3.90 MiB`，閒置記憶體 `3.8 MiB`，v0.5.0 mock 延遲 `+61–91 µs` p50）** |
| **零模型清單漂移** | 各用戶端自行維護 | 需維護獨立模型目錄或分類器，容易失步 | **零漂移 — 原樣轉送上游模型 ID 與 `/v1/models`** |
| **OpenAI ↔ Anthropic 雙向橋接** | 不支援（用戶端綁定各自原生 API） | 基於目錄的多廠商路由與轉換 | **無狀態雙向 Messages ↔ Chat 與 Responses → Messages（`/bridge/v1/*`，fail-closed，金鑰隔離）** |
| **任務預算與防迴圈** | 無（死迴圈直接打向上游） | 視代理外掛或額外設定而定 | **內建單請求／任務位元組與次數上限 + 重複視窗攔截（`HTTP 400`，`x-should-retry: false`）** |
| **安全冪等 503 容錯移轉** | 手動修改設定並重啟用戶端 | 依代理策略自動路由／重試 | **依序備用與選用跨協定 `503` 切換，受 `--shared-idempotency` + `Idempotency-Key` + 獨立金鑰閘控** |
| **可逆 `.kestrel.bak` 接線** | 手改 3 份檔案，易遺失原設定 | 需手動或依代理說明逐一設定 | **一鍵 `connect` / `disconnect`，自動 `.kestrel.bak` 備份與逐位元組還原 + `kestrel doctor`** |
| **桌面系統匣 + Android 遠端熔斷** | 手動中止終端機程序 | Web 控制台／代理面板 | **Tauri 2 桌面端 + 系統匣 + 區網 HTTPS PWA 與正式簽署 Android APK 遠端暫停** |

### 最短試用路徑

1. **桌面 App（v0.6.0）：** 下載 [macOS arm64 (.dmg)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-macos-arm64.dmg)、[Windows x64 (.msi)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-windows-x64.msi) 或 [Linux x64 (.AppImage)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-linux-x64.AppImage)（安裝檔未簽署，請至 [Releases](https://github.com/wnzai/kestrel/releases/tag/v0.6.0) 核對 `SHA256SUMS.txt`）。開啟後確認頂端顯示 `127.0.0.1:8787` 運作中，直接點擊 **接入** Claude Code／Codex／OpenCode（隨時點擊 **中斷** 還原）。
2. **命令列 CLI（macOS arm64／Linux x86_64）：**
   ```sh
   curl -fsSL https://raw.githubusercontent.com/wnzai/kestrel/v0.6.0/scripts/install.sh | sh -s -- v0.6.0
   kestrel init --upstream http://127.0.0.1:8080 && kestrel up
   kestrel connect codex && kestrel doctor   # 可還原：kestrel disconnect codex && kestrel down
   ```
   *（若 Codex 已有自訂供應商，請搭配 `OPENAI_API_KEY` 使用 `codex --profile kestrel`。）*
3. **一句話讓 AI 助手安裝：**
   > 請從 github.com/wnzai/kestrel 安裝 Kestrel，核對發行檔校驗碼，詢問我的上游與用戶端，執行 init 和 up，接入已關閉的用戶端，再用 healthz 和 status 驗證，勿呼叫付費 API。

> [!NOTE]
> **區分暫停模擬與真實請求：** [官網互動式暫停／恢復示範](https://wnzai.github.io/kestrel/?lang=zh-TW#live-demo)（以及上方桌面截圖中的 mock 狀態資料）皆為純前端／本機模擬，不會連線到你的電腦，也不會送出任何網路請求。當你在本機 `127.0.0.1:8787` 執行 `kestrel` 後，**放行的真實請求**會攜帶用戶端原本的 API key（`x-api-key` 或 `Authorization`）轉送至你設定的上游；**超預算、重複或暫停期間的請求**會在本機直接拒絕，不會送往上游。

[官網](https://wnzai.github.io/kestrel/?lang=zh-TW) · [快速開始](#start) · [桌面 App](#桌面-app) · [故障排查](#help) · [閘道額外負擔](#performance) · [Releases](https://github.com/wnzai/kestrel/releases) · [討論](https://github.com/wnzai/kestrel/discussions) · [更新紀錄](CHANGELOG.md) · [貢獻指南](CONTRIBUTING.md) · [安全性政策](SECURITY.md)

## 為什麼比 [Magpie](https://github.com/yetone/magpie) 做得更少？

Kestrel 原樣轉送模型名稱和 /v1/models，不維護容易失去同步的目錄，也不內建外掛市集、MCP Hub 或自動分類器。預設只需一個 API，需要時再依協定分流。

桌面版與 CLI 共用連線設定。請先關閉用戶端。連接時將各檔案備份為 .kestrel.bak 並寫入 .kestrel.json 標記。中斷時會還原原始內容或刪除新建的檔案。若另有修改，請先手動合併。doctor 檢查連接埠、TCP 延遲與連線設定。可用 --home DIR 隔離環境。

```sh
kestrel init --upstream http://127.0.0.1:8080
kestrel connect all
kestrel doctor
kestrel serve --anthropic-upstream http://127.0.0.1:8081 --openai-upstream http://127.0.0.1:8082 --fallback http://127.0.0.1:8083,http://127.0.0.1:8084
```

`kestrel connect <claude|codex|opencode|all>` · `kestrel disconnect <claude|codex|opencode|all>` · `kestrel doctor --home DIR`

| CLI | 環境變數 | API |
| --- | --- | --- |
| `--anthropic-upstream` | `KESTREL_ANTHROPIC_UPSTREAM` | /v1/messages |
| `--openai-upstream` | `KESTREL_OPENAI_UPSTREAM` | /v1/responses · /v1/responses/* · /v1/chat/completions · /v1/models |
| `--fallback` | `KESTREL_FALLBACK_UPSTREAMS` | URL,URL |
| `--anthropic-api-key` | `KESTREL_ANTHROPIC_API_KEY` | 僅用於轉送至 Anthropic 的獨立金鑰（僅限 CLI/環境變數，不寫入 `kestrel.env`） |
| `--openai-api-key` | `KESTREL_OPENAI_API_KEY` | 僅用於轉送至 OpenAI 的獨立金鑰（僅限 CLI/環境變數，不寫入 `kestrel.env`） |
| `--shared-idempotency` | `KESTREL_SHARED_IDEMPOTENCY` | 允許攜帶非空 `Idempotency-Key` 的 POST 請求在故障時安全切換 |

僅在連線失敗、逾時、HTTP 429/5xx 或明確指出額度用盡（402/422）時依序切換。串流開始後或 HTTP 200 空回應絕不切換。逾時時原伺服器仍可能已處理請求。 **只設定可信任的網址。每次嘗試都會轉送原始請求本文及 Authorization 或 x-api-key。無遙測。** POST 送出後須啟用 --shared-idempotency，且可信上游共用 Idempotency-Key 去重才能切換。

`GET /kestrel/status` → `upstreams`, `current_upstream`, `failover_count`, `failovers` · [CLI / Desktop](docs/architecture.md) · [v0.6.0 發行說明](docs/releases/v0.6.0.md)（雙向 Chat ↔ Messages 與無狀態 Responses 橋接、SSE 檢查、503 安全切換與正式簽署 Android APK）




> Kestrel 統計的是**請求本文位元組數**，以及上游主動報告的模型 token。這些都是用於護欄的用量估算，不是真實帳單，也不代表費用。

重新啟動會清空記憶體，最多 4096 個任務及 4096 個有效摘要。無內建驗證或負載平衡。

<a id="start"></a>

## 安裝

需要 Rust 工具鏈（MSRV 1.88+）和 Cargo。

```sh
git clone https://github.com/wnzai/kestrel.git && cd kestrel
cargo build --release --locked
```

也可以直接用 `cargo install --path . --locked`，把執行檔裝到 `~/.cargo/bin`。

Linux x86_64 和 macOS arm64 可以安裝 [GitHub Release](https://github.com/wnzai/kestrel/releases) 預編譯版本，腳本會驗證 `.sha256` 後裝到 `~/.local/bin`：

```sh
curl -fsSL https://raw.githubusercontent.com/wnzai/kestrel/main/scripts/install.sh | sh             # 最新版本
curl -fsSL https://raw.githubusercontent.com/wnzai/kestrel/v0.6.0/scripts/install.sh | sh -s -- v0.6.0  # 指定版本
```

如果提示 `~/.local/bin` 不在 `PATH` 中，按提示執行那行 `export PATH=...`。

Docker Compose 只在主機回送位址 `127.0.0.1:8787` 上釋出埠：

```sh
KESTREL_UPSTREAM=http://upstream.example.invalid:8080 docker compose up --build
curl --fail http://127.0.0.1:8787/healthz
```

更多預編譯安裝、容器和健康檢查細節見[部署說明](docs/deployment.md)，各平臺的驗證範圍見[支援矩陣](docs/support-matrix.md)。

## 桌面 App

Kestrel 桌面版（`app/`，Tauri 2）包裝同一個 `kestrel` 執行檔：一鍵啟動和停止閘道，像 `kestrel init` 一樣寫設定，為 Claude Code、Codex、OpenCode 顯示可複製的連線指令，並可修改預算和重複偵測時間範圍。儀表板每秒讀取閘道本機的 `GET /kestrel/status`，顯示各任務的預算進度條、上游連通性、p50/p99 延遲，以及最近請求（被攔下的標紅並顯示原因）。亮暗主題和介面語言跟隨系統（支援八種語言，可在頂欄手動切換）。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dashboard-zh-dark.png" />
  <img src="docs/screenshots/app-dashboard-zh-light.png" alt="Kestrel 桌面版儀表板：上游可連線、p50 和 p99 延遲、三個任務預算進度條（其中一個已用滿），以及請求列表，兩條被攔下的請求標紅並顯示原因。" width="900" />
</picture>

[Kestrel Desktop v0.6.0](https://github.com/wnzai/kestrel/releases/tag/v0.6.0) · macOS arm64 (`.dmg`) · Windows x64 (`.msi`, `.exe`) · Linux x64 (`.AppImage`, `.deb`)

安裝檔未經簽署，macOS Gatekeeper 和 Windows SmartScreen 可能會顯示警告。本機建置：

```sh
cargo build --release --locked
mkdir -p app/src-tauri/binaries
cp target/release/kestrel "app/src-tauri/binaries/kestrel-$(rustc -vV | sed -n 's/host: //p')"
cd app && npm ci && npx tauri build
```

`npm test`（vitest）和 `npm run screenshots`（無介面 Chrome，接 mock 狀態資料）不開啟視窗即可測試介面；`app/src-tauri` 下的 `cargo test` 會驅動真實執行檔完成 init、啟動、讀取狀態、停止。

### 狀態介面

`GET /kestrel/status` 只回應來自回送位址且 `Host` 為本機的請求（其他請求返回 `403`，也能擋住 DNS rebinding 網頁）。返回欄位：`version`、`uptime_s`、`config`（監聽位址、上游和全部預算參數）、`upstream`（每 10 秒 TCP 探測一次的 `reachable`、`target`、`connect_ms`、`error`）、`latency`（已轉發請求的 `samples`、`p50_ms`、`p99_ms`）、`tasks`（按任務識別碼列出 `requests` 和 `input_bytes` 的 `used` / `limit` / `remaining`，以及 `output_bytes` 和 `model_tokens`）、`recent_requests`（最近 200 條：`method`、不含查詢字串的 `path`、`status`、`duration_ms`、`blocked`、`reason`、`task`）。不包含任何 API key、請求本文、查詢字串或模型文字。

## 最小命令

```sh
kestrel init --upstream http://127.0.0.1:8080   # 寫入 ~/.config/kestrel/kestrel.env 和 Codex、OpenCode 設定
kestrel serve                                   # 監聽 http://127.0.0.1:8787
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

將 `kestrel init` 生成的設定複製到 Codex 目錄。

```sh
cp ~/.config/kestrel/codex.config.toml "${CODEX_HOME:-$HOME/.codex}/kestrel.config.toml"
export OPENAI_API_KEY=sk-...
codex --profile kestrel
```

`codex.config.toml` 的內容如下。

```toml
model = "gpt-5.5"
model_provider = "kestrel"

[model_providers.kestrel]
name = "Kestrel"
base_url = "http://127.0.0.1:8787/v1"
env_key = "OPENAI_API_KEY"
wire_api = "responses"
```

**OpenCode** (OpenAI Chat Completions, `Authorization: Bearer`)

```sh
export OPENAI_API_KEY=sk-...
OPENCODE_CONFIG=~/.config/kestrel/opencode.json opencode
```

也可以把以下 `provider.kestrel` 合併到專案的 `opencode.json`。

```json
{
  "$schema": "https://opencode.ai/config.json",
  "provider": {
    "kestrel": {
      "npm": "@ai-sdk/openai-compatible",
      "name": "Kestrel",
      "options": { "baseURL": "http://127.0.0.1:8787/v1", "apiKey": "{env:OPENAI_API_KEY}" },
      "models": { "gpt-5.5": { "name": "gpt-5.5" } }
    }
  },
  "model": "kestrel/gpt-5.5"
}
```

透過 `kestrel init --model <name>` 為 Codex 和 OpenCode 選擇上游支援的模型。2026-12-22 已用 Claude Code 2.1.332、codex-cli 0.179.0、opencode 1.19.6 分別透過本地 mock 完成含工具呼叫的流式對話，見 [請求回放](tests/clients.rs)。

| 用戶端 | 設定任務請求頭 |
| --- | --- |
| Claude Code | `export ANTHROPIC_CUSTOM_HEADERS='X-Kestrel-Task-Id: refactor-42'` |
| Codex | `[model_providers.kestrel]`: `http_headers = { "X-Kestrel-Task-Id" = "refactor-42" }` |
| OpenCode | `provider.kestrel.options`: `"headers": { "X-Kestrel-Task-Id": "refactor-42" }` |

## 設定示例

參數優先順序為 CLI 參數、`KESTREL_*` 環境變數、設定檔（`$KESTREL_CONFIG`，預設 `~/.config/kestrel/kestrel.env`）：

```sh
export KESTREL_UPSTREAM=http://127.0.0.1:8080
export KESTREL_LISTEN=127.0.0.1:8787
export KESTREL_MAX_TASK_REQUESTS=16
export KESTREL_DUPLICATE_WINDOW_MS=2000
kestrel serve
```

| CLI 參數 | 環境變數 | 預設值 |
| --- | --- | --- |
| `--listen` | `KESTREL_LISTEN` | `127.0.0.1:8787` |
| `--upstream` | `KESTREL_UPSTREAM` | 必填 |
| `--max-request-bytes` | `KESTREL_MAX_REQUEST_BYTES` | 1,048,576 |
| `--max-task-requests` | `KESTREL_MAX_TASK_REQUESTS` | 32 |
| `--max-task-input-bytes` | `KESTREL_MAX_TASK_INPUT_BYTES` | 8,388,608 |
| `--duplicate-window-ms` | `KESTREL_DUPLICATE_WINDOW_MS` | 2,000（0 表示關閉） |
| `--max-identical-requests` | `KESTREL_MAX_IDENTICAL_REQUESTS` | 3 |
| `--max-attempts` | `KESTREL_MAX_ATTEMPTS` | 1 |
| `--retries` | `KESTREL_RETRIES` | 0 |

任務級預算需要請求帶上 `X-Kestrel-Task-Id`。識別碼由 1 到 64 個 ASCII 字母、數字、點、連字元或下劃線組成，無效識別碼返回 400。

```sh
curl -s http://127.0.0.1:8787/v1/chat/completions \
  -H "Authorization: Bearer $YOUR_KEY" \
  -H "X-Kestrel-Task-Id: refactor-42" \
  -H "Content-Type: application/json" \
  -d '{"model":"local","messages":[{"role":"user","content":"hi"}]}'
```

## 預設本機繫結

預設監聽 `127.0.0.1:8787`，只接受本機連線。埠被佔用時會提示改用 `--listen`；傳 `--listen 127.0.0.1:0` 可讓系統分配埠。如需監聽其他地址，必須顯式設定 `--listen`。閘道本身沒有身分驗證，繫結到非回送位址前請自行評估風險。

## 隱私邊界

- Kestrel 不讀取金鑰檔案。`Authorization` 或 `x-api-key` 由用戶端請求頭傳入，並原樣轉發給上游。
- stderr 日誌只記錄時間、路徑、狀態碼、估算位元組、嘗試次數、錯誤原因和回應用量，不記錄查詢字串、請求本文、`Authorization`、`x-api-key`、原始任務識別碼和模型文字。
- 任務與用戶端認證資訊（`Authorization` 和 `x-api-key`）繫結隔離，回應統計用程序內編號關聯任務。
- 閘道只向 `--upstream` 指定的地址發請求，沒有遙測，也沒有其他外部連線。

## 行為說明

- **單請求預算**：按請求本文位元組計量。正常轉發的回應帶 `x-kestrel-estimate-bytes` 和 `x-kestrel-limit-bytes`。超限返回 400 和 `x-should-retry: false`，錯誤 JSON 含可讀的 `error.message`（說明該調哪個參數）以及 `reason`、`estimate`、`limit` 和 `unit`。返回 400 而不是 429，是因為 Claude Code、Codex 和 OpenCode 會把 429 當作上游限流反覆重試或隱藏原因。沒有 Content-Length 時，拒絕回應裡的位元組估算是已知下界。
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
| `kestrel: no upstream configured. Run kestrel init --upstream <URL> ...` | 未指定上游。執行 `kestrel init --upstream <URL>` 或設定 `KESTREL_UPSTREAM`。 |
| `kestrel: 127.0.0.1:8787 is already in use, probably by another kestrel ...` | 連接埠被佔用。停止其他程序，或使用 `--listen 127.0.0.1:<port>` 並更新用戶端地址。 |
| `drop the trailing /v1: clients already send /v1/... paths` | 刪除上游地址末尾的 `/v1`。 |
| stderr `upstream_unreachable` at start; client shows `502 Kestrel: could not connect to the upstream ...` | 啟動上游或修正 `--upstream`，需要重試時使用 `--retries 2 --max-attempts 3`。 |
| `400 Kestrel: request body is N bytes, over the per-request limit of 1048576 ...` | 壓縮會話或調高 `--max-request-bytes`（最高 64 MiB）。Claude Code 首輪就約 90 KB。 |
| `400 Kestrel: this task already used its 32 requests ...` / `... over its limit of ...` | 更換 `X-Kestrel-Task-Id`，或調高 `--max-task-requests` / `--max-task-input-bytes`。 |
| `400 Kestrel: identical request #4 inside the duplicate window ...` | 2 秒內提交了 4 次相同請求。檢查重試迴圈，調高 `--max-identical-requests` 或用 `--duplicate-window-ms 0` 關閉檢測。 |
| `400 Kestrel: X-Kestrel-Task-Id must be sent once, as 1-64 characters ...` | 檢查任務識別碼是否合法，確保請求頭只傳送一次。 |

<a id="performance"></a>

## 閘道額外負擔

在 Apple M5（10 核）、macOS 26.5 上，用 release 建置對本程序內立即回應的 mock 上游實測，每個請求帶 4 KiB 請求本文和 `x-api-key`。流式回覆是 22 個逐塊傳送的 Anthropic 風格 SSE 事件。“直連”指同一用戶端不經 Kestrel 直接請求 mock，取三次執行的中位數：

**v0.4.x · 2026-12-22** · [v0.6.0 ↗](docs/releases/v0.6.0.md#local-verification)

| 場景 | 直連 p50 | 經 Kestrel p50 | 直連 p99 | 經 Kestrel p99 | 直連吞吐 | 經 Kestrel 吞吐 |
| --- | --- | --- | --- | --- | --- | --- |
| 非流式 JSON | 35 µs | 87 µs（+51 µs） | 67 µs | 108 µs（+41 µs） | 39,300 req/s | 15,300 req/s |
| 流式 SSE | 201 µs | 285 µs（+82 µs） | 258 µs | 329 µs（+69 µs） | 23,000 req/s | 7,400 req/s |

延遲是 200 次預熱後的 2,000 次序列請求，使用預設參數。吞吐是 32 個併發連線持續 5 秒，並設 `--duplicate-window-ms 0`，因為預設的重複追蹤器在 2 秒視窗內最多記錄 4,096 個不同請求本文，每秒新請求超過約 2,000 個時會返回 `duplicate_tracker_capacity`。Kestrel 常駐記憶體空閒時 3.6 MiB，壓測後 5.8 MiB。

復現：

```sh
cargo build --release --locked
cargo run --release --locked --example overhead -- target/release/kestrel
```

## 測試

```sh
cargo test --offline --locked
```

`tests/gateway.rs` 中的整合測試只連線本機 mock 上游。依賴下載後，測試不需要網際網路或模型。

## 官網

靜態官網在 [`site/`](site/index.html)，使用內嵌 CSS 和[本地語言包](site/languages.js)，不載入外部字型或第三方腳本。[Pages workflow](.github/workflows/pages.yml) 會連同 logo、favicon、hero、終端機示範、桌面端截圖和 [`assets/social-preview.png`](assets/social-preview.png) 一起釋出。

[Image 2.5](assets) · `icon.png` · `hero-light.webp` · `hero-dark.webp` · `social-preview.png` · `desktop-demo.gif`
