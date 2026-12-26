<div align="center">

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · **日本語** · [한국어](README.ko.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [Français](README.fr.md)

<a href="https://wnzai.github.io/magpie-rust/?lang=ja">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/mark-dark.svg" />
  <img src="assets/brand/mark.svg" width="88" height="88" alt="Magpie-Rust" />
</picture>
</a>

<h1>Magpie-Rust</h1>

**API キー利用者向けの 6.7 MiB シートベルト。**

<a href="https://wnzai.github.io/magpie-rust/?lang=ja">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
  <img src="assets/banner-light.svg" width="100%" alt="Magpie-Rust — API キー利用者向けの 6.7 MiB シートベルト：17倍軽量・4.6 MiB RAM・+61 µs p50・429 自動切替・スマホ緊急停止" />
</picture>
</a>

### **深夜 2 時に Claude Code が `429` で止まる、あるいは暴走エージェントが一晩で API 請求を焼き尽くす。**

**Magpie-Rust は API キー利用者向けの `6.7 MiB` 純 Rust シートベルト**（**17倍軽量**、`4.6 MiB` アイドル RAM、`+61 µs` p50）です。`magpie-rust setup` だけで Claude Code / Codex / OpenCode / Gemini CLI を配線し、`429`・`usage` ルーティング、メモリ内プライバシー保護、コスト集計、`5xx` 二重課金防止、スマホ緊急停止を有効化できます。

[![Stars](https://img.shields.io/github/stars/wnzai/magpie-rust?style=flat-square&color=2563EB&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust) [![Release](https://img.shields.io/github/v/release/wnzai/magpie-rust?style=flat-square&color=0B0B0E&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/releases/tag/v0.12.2) [![Downloads](https://img.shields.io/github/downloads/wnzai/magpie-rust/total?style=flat-square&color=0B0B0E&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/releases) [![Binary](https://img.shields.io/badge/binary-6.7%20MiB-2563EB?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.12.2.md) [![Idle RAM](https://img.shields.io/badge/idle%20RAM-4.6%20MiB-0B0B0E?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.5.0.md#local-verification) [![p50 Overhead](https://img.shields.io/badge/p50-+61%20%C2%B5s-10B981?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.5.0.md#local-verification) [![License MIT](https://img.shields.io/badge/license-MIT-0B0B0E?style=flat-square&labelColor=F8FAFC)](LICENSE) [![CI](https://img.shields.io/github/actions/workflow/status/wnzai/magpie-rust/ci.yml?branch=main&style=flat-square&label=CI&color=2563EB&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/actions/workflows/ci.yml)

**[🌐 公式サイト](https://wnzai.github.io/magpie-rust/?lang=ja)** · **[🕹️ ライブデモ](https://wnzai.github.io/magpie-rust/?lang=ja#live-demo)** · **[⬇️ macOS](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-desktop-macos-arm64.dmg)** · **[⬇️ Windows](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-desktop-windows-x64.msi)** · **[⬇️ Linux](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-desktop-linux-x64.AppImage)** · **[⬇️ Android](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-android-v0.12.2-vc36-release.apk)** · **[⭐ Star](https://github.com/wnzai/magpie-rust)**

**[インストール不要のデモ](https://wnzai.github.io/magpie-rust/#live-demo) · [初回起動と警告](docs/first-run.md)**

```sh
brew install wnzai/tap/magpie-rust
# または: curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.2/scripts/install.sh | sh -s -- v0.12.2
```

```sh
magpie-rust setup          # interactive wizard (provider, agent, up, smoke test)
magpie-rust import-magpie  # one-click migrate providers, key pools & quotaGroups
magpie-rust privacy on     # optional in-memory secret redaction
magpie-rust quota          # tokens, USD cost, live upstream quotaGroups & failovers
```

<a href="https://wnzai.github.io/magpie-rust/?lang=ja#live-demo">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/demo-dark.gif" />
  <img src="docs/screenshots/demo-light.gif" width="900" alt="Magpie-Rust インタラクティブステージ（シミュレーション）：エージェントの provider/model 割当、429 フェイルオーバー、プロファイル切替、クォータバー、ループ遮断、スマホ PAUSE ボタン。" />
</picture>
</a>

<sub>公式サイトのシミュレーションデモ（ローカル接続・課金なし）— <a href="https://wnzai.github.io/magpie-rust/?lang=ja#live-demo">ブラウザで今すぐ試す ↗</a></sub>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/showcase-dark.svg" />
  <img src="assets/showcase-light.svg" alt="エージェント → 127.0.0.1:8787 の magpie-rust → 429 自動切替・OpenAI ↔ Anthropic ブリッジ・スマホ遮断を備えたプロバイダープール。" width="960" />
</picture>

</div>

### Magpie-Rust を選ぶ理由

| 比較項目 | 🦀 **Magpie-Rust（`v0.12.2`）** | 🐦 **[Magpie](https://github.com/yetone/magpie)（`v0.1.7254`）** | 😵 **直接接続 / 手動キー管理** |
| :--- | :--- | :--- | :--- |
| **サブスクログイン（ChatGPT Pro / Claude Max）** | `auth import` + サブスク透過（同一エージェント自身のサブスクに安全ベルト＋`429` キー切替を追加；規約遵守のためクロスエージェント共有なし） | ✅ クロスエージェント共有 | ❌ |
| **CLI バイナリ（macOS arm64）** | **`6.7 MiB`** 純 Rust（**17倍軽量**） | `111.1 MiB` Go バイナリ | — |
| **デスクトップ DMG（macOS）** | **`6.1 MiB`** Tauri 2 DMG（**7.4倍軽量**） | `44.5 MiB` DMG | — |
| **アイドル / 負荷後 RAM** | **`4.6 MiB`** アイドル · **`5.6 MiB`** 負荷後 | Go ランタイム + GUI | — |
| **追加 p50 レイテンシ** | **`+61 µs`** JSON · **`+91 µs`** SSE（Apple M5） | ローカル Go プロキシ | `0 µs` |
| **Magpie 風 CLI コマンド** | ✅ `claude`/`codex`/`opencode`/`gemini`・`group`・`save`/`use`・`quota` | ✅ ネイティブ | ❌ 設定を手動編集 |
| **実機 Claude Code & Codex 0.179.0** | ✅ [`tests/clients.rs`](tests/clients.rs) で検証済み | ✅ ネイティブ | ネイティブ API のみ |
| **`429` 自動切替 & 異プロトコル橋渡し** | ✅ 自動切替 + fail-closed OpenAI ↔ Anthropic ブリッジ | ✅ 標準搭載 | ❌ 429 で停止 |
| **`5xx` 二重課金防止** | ✅ デフォルト安全（`Idempotency-Key` / `--failover-on-5xx`） | 通常リトライ | ❌ クライアント依存 |
| **タスク別ループ防止予算** | ✅ ローカル `HTTP 400` + 重複ウィンドウ遮断（`X-Magpie-Task-Id`） | ❌ なし | ❌ 無限ループで課金 |
| **スマホ緊急停止** | ✅ LAN HTTPS PWA + `~80 KiB` 署名済 APK → `HTTP 503` | ❌ なし | ❌ 遠隔停止不可 |
| **バイト単位の設定復元** | ✅ ロスレス `.magpie-rust.bak`（旧 `.magpie-rust.bak` も復元可） | 設定上書き | ❌ 手動バックアップ |
| **プライバシー保護（脱敏）** | ✅ `magpie-rust privacy on`（安定プレースホルダ、JSON/SSE/異プロトコル復元、メモリ限定） | ✅ 標準搭載 | ❌ 機密を平文送信 |
| **コスト統計** | ✅ 内蔵料金表 + `price set` 上書き、`quota` に USD コスト列 | ✅ 標準搭載 | ❌ 請求画面で確認 |
| **`usage` ルーティング** | ✅ `failover` / `round-robin` / `usage`（使用量最少を優先） | ✅ 標準搭載 | ❌ 手動切替 |
| **LAN 共有 + 呼び出し元別上限** | ✅ `magpie-rust share on` + `key add`（SHA-256 ハッシュ、日次トークン/月次 USD 上限 → `429`、`/api/status` 認証） | ✅ 内蔵 | ❌ 生の API キーを共有 |
| **`pace` ルーティング** | ✅ `routing=pace`（`残枠 / リセットまでの時間` で優先、`--quota-limit` / `--quota-reset` 連動） | ✅ 内蔵 | ❌ 手動切替 |
| **向いている人（Who it's for）** | API キー・コーディングプラン（GLM / Kimi / DeepSeek）・ローカルモデルで 429 停止と暴走課金を防ぎたい開発者 | ログイン済み ChatGPT Pro / Claude Max / Copilot サブスクを束ねたい人 | 単一キーの手動利用 |

<sub>**再現可能な出典：** バイナリおよび DMG サイズは `gh release view v0.12.2` と `gh api repos/yetone/magpie/releases/latest`（`v0.1.7254`）より取得。レイテンシと RSS は Apple M5 の `v0.5.0` ローカル mock 計測（`cargo run --release --locked --example overhead -- target/release/magpie-rust`）。</sub>

> **対象範囲とサブスク透過：** API キー、キー型コーディングプラン（GLM・Kimi・DeepSeek など）、ローカルモデル向けに設計されており、**同一エージェントのサブスク透過**（`magpie-rust claude passthrough`：自身のサブスクにループ防止予算・スマホ緊急停止・任意の `429` API キー切替を追加）にも対応します
>
> ログイン済みの CLI から `magpie-rust auth import codex` で OAuth 認証情報を取り込めます（`claude`、`gemini` にも対応）。トークンは `~/.config/magpie-rust/magpie.json`（Unix では 0600）に保存されます。状態は `magpie-rust auth status` で確認し、アカウントで利用可能なモデルを選択してください。例 `magpie-rust codex codex-oauth/gpt-5.6-luna`。

### 1 行でインストール

```sh
brew install wnzai/tap/magpie-rust
# または: curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh
# アカウントを追加（キーは環境変数のみ）
magpie-rust provider add anthropic --api-key-env ANTHROPIC_API_KEY
magpie-rust provider add openai --api-key-env OPENAI_API_KEY
magpie-rust provider add deepseek --api-key-env DEEPSEEK_API_KEY
# プランをまたぐフェイルオーバーグループ
magpie-rust group add opus-pool models=anthropic/claude-opus-5-5,openai/gpt-5.5,deepseek/deepseek-v4 routing=failover
# エージェントを割り当てて保存
magpie-rust claude group/opus-pool
magpie-rust codex deepseek/deepseek-v4
magpie-rust save work && magpie-rust use work
# 起動、診断、使用量台帳を確認
magpie-rust up && magpie-rust doctor && magpie-rust quota
```

macOS arm64 / Linux x86_64 対応。スクリプトが `.sha256` を検証し、`magpie-rust`（互換エイリアス `magpie-rust` も）を `~/.local/bin` にインストールします。Windows は Releases から `.zip` を取得してください。

### 🤖 AI エージェントに任せる

> github.com/wnzai/magpie-rust から magpie-rust をインストールし（`brew install wnzai/tap/magpie-rust` またはチェックサム検証スクリプト）、`magpie-rust provider add` でプロバイダーを追加、フェイルオーバーグループを作成、`magpie-rust claude group/<name>` でエージェントを割り当て、`magpie-rust up` と `magpie-rust doctor` を実行し、有料リクエストを送らずに `magpie-rust quota` を表示してください。

### ダウンロード（v0.12.2）

| macOS | Windows | Linux | Android 遮断端末 |
| :---: | :---: | :---: | :---: |
| [`.dmg` arm64](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-desktop-macos-arm64.dmg) | [`.msi`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-desktop-windows-x64.msi) · [`.exe`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-desktop-windows-x64.exe) | [`.AppImage`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-desktop-linux-x64.AppImage) · [`.deb`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-desktop-linux-x64.deb) | [`.apk`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-android-v0.12.2-vc36-release.apk) |
| [CLI `.tar.gz`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-macos-arm64.tar.gz) | [CLI `.zip`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-windows-x86_64.zip) | [CLI `.tar.gz`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/magpie-rust-linux-x86_64.tar.gz) | [`SHA256SUMS.txt`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.2/SHA256SUMS.txt) |

> [!TIP]
> **macOS 検疫なし 1 行インストール（ダブルクリックですぐ起動）：** `curl` 経由は quarantine 属性が付きません：
> ```sh
> curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.2/scripts/install.sh | sh -s -- --desktop v0.12.2
> ```
> ブラウザから `.dmg` をダウンロードした場合（ad-hoc 署名済み・Apple 公証なし）：**macOS 15 以降**は一度起動を試みた後、**システム設定 → プライバシーとセキュリティ → このまま開く**から許可してください（macOS 11–14 は右クリック → 開く）。

> [!NOTE]
> **正直な注記：** サイトのステージ、GIF、スクリーンショットはシミュレーションまたはモックデータで、あなたのマシンには接続しません。旧 `MAGPIE_RUST_*`、`X-Magpie-Task-Id`、`.magpie-rust.bak`、`magpie-rust` エイリアスも後方互換として維持されます。

## [Magpie](https://github.com/yetone/magpie) よりも機能を絞った理由

モデル名と /v1/models を変更せず転送します。同期ずれを招く独自カタログ、プラグイン市場、MCP Hub、自動分類器はありません。通常は API 1 つで十分で、必要な場合だけプロトコル別に設定できます。

デスクトップと CLI は同じ接続設定を使います。クライアントを終了してから接続すると、各ファイルに .magpie-rust.bak と .magpie-rust.json が付きます。解除すると元のバイト列を復元し、新規ファイルは削除します。変更があれば手動で統合してください。doctor はポート、TCP 遅延と接続設定を確認します。隔離には --home DIR を使います。

```sh
magpie-rust init --upstream http://127.0.0.1:8080
magpie-rust connect all
magpie-rust doctor
magpie-rust serve --anthropic-upstream http://127.0.0.1:8081 --openai-upstream http://127.0.0.1:8082 --fallback http://127.0.0.1:8083,http://127.0.0.1:8084
```

`magpie-rust connect <claude|codex|opencode|all>` · `magpie-rust disconnect <claude|codex|opencode|all>` · `magpie-rust doctor --home DIR`

| CLI | 環境変数 | API |
| --- | --- | --- |
| `--anthropic-upstream` | `MAGPIE_RUST_ANTHROPIC_UPSTREAM` | /v1/messages |
| `--openai-upstream` | `MAGPIE_RUST_OPENAI_UPSTREAM` | /v1/responses · /v1/responses/* · /v1/chat/completions · /v1/models |
| `--fallback` | `MAGPIE_RUST_FALLBACK_UPSTREAMS` | URL,URL |
| `--anthropic-api-key` | `MAGPIE_RUST_ANTHROPIC_API_KEY` | Anthropic 転送専用の独立キー（CLI／環境変数のみ、`magpie-rust.env` には未保存） |
| `--openai-api-key` | `MAGPIE_RUST_OPENAI_API_KEY` | OpenAI 転送専用の独立キー（CLI／環境変数のみ、`magpie-rust.env` には未保存） |
| `--shared-idempotency` | `MAGPIE_RUST_SHARED_IDEMPOTENCY` | 非空の `Idempotency-Key` を持つ POST の安全フェイルオーバーを許可 |

接続失敗、タイムアウト、HTTP 429/5xx、明示的な枠の超過（402/422）の場合のみ順に切り替えます。配信開始後や空の HTTP 200 では切り替えません。タイムアウト時も元のサーバーで処理済みの可能性があります。 **信頼できる転送先のみ指定してください。各転送先に元の本文と Authorization または x-api-key が送られます。テレメトリはありません。** POST 送信後の切替には --shared-idempotency と信頼済み接続先で共有する Idempotency-Key が必要です。

`GET /api/status` → `upstreams`, `current_upstream`, `failover_count`, `failovers` · [CLI / Desktop](docs/architecture.md) · [v0.12.2 リリースノート](docs/releases/v0.12.2.md)（双方向 Chat ↔ Messages とステートレス Responses 変換、SSE 検証、503 安全切替、正式署名 Android APK）


- **利用上限** — 本文のバイト数をリクエストごとに、合計バイト数と回数を X-Magpie-Task-Id ごとに制限します。HTTP 400 の error.message に変更すべき引数を示し、reason、estimate、limit を返します。
- **重複の防止** — メソッド、パス、クエリ、認証情報、タスク、本文が同じリクエストが一定期間内の上限を超えると、転送前に拒否します（duplicate_request）。
- **JSON / SSE** — JSON と SSE はバイト順を維持します。ツールの差分がないまま tool_calls で終了した場合や転送先との接続が切れた場合はエラーで終了し、配信開始後は再試行しません。

> 上限はリクエスト数と本文のバイト数で判定します。出力バイト数と報告されたトークン数は統計専用です。推定値は請求額や削減額を示すものではありません。 再起動でリセットされ、最大 4096 タスクと 4096 件のダイジェストを保持します。組み込み認証と負荷分散はありません。



<a id="start"></a>

## クイックスタート

### 1. インストール

Linux x86_64 · macOS arm64 — 最新リリースを .sha256 で検証して ~/.local/bin にインストールします。

```sh
curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh
magpie-rust --version
```

必要に応じて表示された `export PATH=...` で `~/.local/bin` を追加してください。バージョン指定は `... | sh -s -- v0.12.2`

Windows x86_64 — ZIP と .sha256 をダウンロードし、Get-FileHash で検証します。 [デプロイ手順](docs/deployment.md#install-a-github-release)

安定版 Rust と Cargo でソースからビルド — `cargo install --locked --git https://github.com/wnzai/magpie-rust`

### 2. 設定と起動

```sh
magpie-rust init --upstream https://api.anthropic.com   # or https://api.openai.com, or http://127.0.0.1:8080
magpie-rust serve
```

`magpie-rust init` は `~/.config/magpie-rust/magpie-rust.env` と同じ場所に Codex プロファイルと OpenCode 設定を作成し、次の手順を表示します。クライアントが `/v1/...` を送るため、ベース URL の末尾に `/v1` は不要です。`magpie-rust serve` はリクエストごとに JSON を 1 行 stderr に出力します。

`http://127.0.0.1:8787` · `curl http://127.0.0.1:8787/healthz` — GET /healthz の 200 ok はゲートウェイの稼働のみを示し、転送先や認証情報は検証しません。

モデル名と /v1/models を変更せず転送します。同期ずれを招く独自カタログ、プラグイン市場、MCP Hub、自動分類器はありません。通常は API 1 つで十分で、必要な場合だけプロトコル別に設定できます。



### 3. クライアント接続

信頼できる転送先のみ指定してください。各転送先に元の本文と Authorization または x-api-key が送られます。テレメトリはありません。

**Claude Code** (Anthropic Messages API, `x-api-key`)

```sh
export ANTHROPIC_BASE_URL=http://127.0.0.1:8787
export ANTHROPIC_API_KEY=sk-ant-...        # sent as x-api-key
claude
```

**Codex** (OpenAI Responses API, `Authorization: Bearer`)

生成されたプロファイルを Codex の設定ディレクトリにコピーします。

```sh
cp ~/.config/magpie-rust/codex.config.toml "${CODEX_HOME:-$HOME/.codex}/magpie-rust.config.toml"
export OPENAI_API_KEY=sk-...
codex --profile magpie-rust
```

`codex.config.toml`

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

または以下の `provider.magpie-rust` をプロジェクトの `opencode.json` に統合します。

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

Codex と OpenCode には転送先で使えるモデルを `magpie-rust init --model <name>` で指定します。以下の各版でローカルモックへのツール呼び出しを含むストリーミングを確認しました。

2026-12-22 · Claude Code 2.1.332 · codex-cli 0.179.0 · opencode 1.19.6 · [`tests/clients.rs`](tests/clients.rs)

### タスク別の上限

`X-Magpie-Task-Id` · 1–64 · `A-Za-z0-9._-` — タスクは ID と認証情報で区別します。ID がなくても本文上限と重複判定は有効です。ヘッダーは 1 回だけ送信してください。

| CLI | X-Magpie-Task-Id |
| --- | --- |
| Claude Code | `export ANTHROPIC_CUSTOM_HEADERS='X-Magpie-Task-Id: refactor-42'` |
| Codex | `[model_providers.magpie-rust]`: `http_headers = { "X-Magpie-Task-Id" = "refactor-42" }` |
| OpenCode | `provider.magpie-rust.options`: `"headers": { "X-Magpie-Task-Id": "refactor-42" }` |

### Docker

Compose はホストのループバック（127.0.0.1:8787）にのみ公開します。コンテナから届く転送先を指定し、外部公開前に認証と TLS を追加してください。

```sh
git clone https://github.com/wnzai/magpie-rust.git && cd magpie-rust
MAGPIE_RUST_UPSTREAM=https://api.anthropic.com docker compose up --build
curl --fail http://127.0.0.1:8787/healthz
```

[デプロイ手順](docs/deployment.md) · [対応環境](docs/support-matrix.md) · [仕組み](docs/architecture.md)

<a id="desktop"></a>

## Magpie-Rust Desktop

[`app/`](app/) — Tauri 2 から同じ magpie-rust を起動・停止し、magpie-rust init と同じ設定を書き込めます。接続コマンドのコピーや上限と重複判定期間の変更も可能です。毎秒 GET /api/status でタスク別の利用状況、接続状態、p50/p99 レイテンシ、最近のリクエストを取得し、拒否したものは理由付きで赤く表示します。テーマは OS に連動し、上部で 8 言語を選べます。

<table><tr>
<td width="78%"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dashboard-ja-dark.png" />
  <img src="docs/screenshots/app-dashboard-ja-light.png" alt="Magpie-Rust Desktop v0.12.2 の実際の画面（モックのステータスで描画。実際の課金リクエストではありません）：可逆なクライアント接続、フェイルオーバー履歴、タスク別上限、ローカルで拒否したリクエスト。" width="100%" />
</picture></td>
<td width="22%"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/phone-dark.png" />
  <img src="docs/screenshots/phone-light.png" alt="スマホ遮断アプリ：スマホから新規リクエストを一時停止（mock.local）" width="100%" />
</picture></td>
</tr></table>

<sub>Magpie-Rust Desktop v0.12.2 の実際の画面（モックのステータスで描画。実際の課金リクエストではありません）：可逆なクライアント接続、フェイルオーバー履歴、タスク別上限、ローカルで拒否したリクエスト。</sub>

[Magpie-Rust Desktop v0.12.2](https://github.com/wnzai/magpie-rust/releases/tag/v0.12.2) · macOS arm64 (`.dmg`) · Windows x64 (`.msi`, `.exe`) · Linux x64 (`.AppImage`, `.deb`)

インストーラーは未署名のため、macOS Gatekeeper や Windows SmartScreen で警告が表示される場合があります。

### ローカルビルド

```sh
cargo build --release --locked
mkdir -p app/src-tauri/binaries
cp target/release/magpie-rust "app/src-tauri/binaries/magpie-rust-$(rustc -vV | sed -n 's/host: //p')"
cd app && npm ci && npx tauri build
```

`npm test` (Vitest) · `npm run screenshots` — 画面を開かずに UI を確認します。後者はモックデータを使うヘッドレス Chrome です。実バイナリの初期化、起動、状態取得、停止は `app/src-tauri` で `cargo test` を実行します。

### `GET /api/status`

クライアントと `Host` の両方がループバックの場合のみ許可し、それ以外は DNS リバインディング対策で `403` を返します。キー、本文、クエリ、モデル出力は含みません。TCP 検査は 10 秒ごと、レイテンシは転送分のみ、履歴は直近 200 件です。

- `version`, `uptime_s`, `config` (`listen`, `upstream`, 利用上限)
- `upstream` → `reachable`, `target`, `connect_ms`, `error`
- `latency` → `samples`, `p50_ms`, `p99_ms`
- `tasks` → ID → `requests`, `input_bytes` (`used` / `limit` / `remaining`), `output_bytes`, `model_tokens`
- `recent_requests` → `method`, `path`, `status`, `duration_ms`, `blocked`, `reason`, `task`
- `providers`、`groups`、`profiles`、`active_profile`、`agent_routes`、`gate`、`usage_ledger` → プロバイダープール、フェイルオーバーグループ、プロファイル、エージェントのルート、スマホ遮断状態、使用量台帳（API キーは含まない）

<a id="help"></a>

## トラブルシューティング

クライアントは 429 をレート制限と解釈して再試行したり理由を隠したりするため、拒否時は 400 を使います。 `x-should-retry: false` · HTTP 400 / 502

| stderr / HTTP | 原因と対処 |
| --- | --- |
| `magpie-rust: no upstream configured. Run magpie-rust init --upstream <URL> ...` | 設定がありません。 `magpie-rust init --upstream <URL>` · `MAGPIE_RUST_UPSTREAM` |
| `magpie-rust: 127.0.0.1:8787 is already in use, probably by another magpie-rust ...` | ポート使用中。使用中のプロセスを停止するか、ポートとクライアント URL を変更します。 `--listen 127.0.0.1:<port>` |
| `drop the trailing /v1: clients already send /v1/... paths` | 末尾の `/v1` を削除します。 `--upstream` |
| `upstream_unreachable` · stderr → `502 Magpie-Rust: could not connect to the upstream ...` | 転送先を起動するか URL を修正します。接続再試行の例 `--upstream` · `--retries 2 --max-attempts 3` |
| `400 Magpie-Rust: request body is N bytes, over the per-request limit of 1048576 ...` | 会話を要約するか上限を上げます（Claude Code の初回だけで約 90 KB）。 `--max-request-bytes` ≤ 64 MiB |
| `400 Magpie-Rust: this task already used its 32 requests ...` / `... over its limit of ...` | タスク上限に達しました。新しい ID を使うか上限を上げます。 `X-Magpie-Task-Id` · `--max-task-requests` / `--max-task-input-bytes` |
| `400 Magpie-Rust: identical request #4 inside the duplicate window ...` | 2 秒で同じ本文を 4 回受信。再試行ループを調べ、上限を上げるか検査を無効にします。 `--max-identical-requests` / `--duplicate-window-ms 0` |
| `400 Magpie-Rust: X-Magpie-Task-Id must be sent once, as 1-64 characters ...` | ヘッダーの値と重複を確認します。 `X-Magpie-Task-Id` · 1–64 · `A-Za-z0-9._-` |

<a id="performance"></a>

## 実測結果

Apple M5 で即時応答するローカルモックを使用。モデル処理時間は含みません。図は処理の概略です。 リリースビルドで同一プロセス内のモックに直接または Magpie-Rust 経由で接続した 3 回の中央値です。各 SSE イベントは個別のチャンクです。

Apple M5 (10 コア) · macOS 26.5 · 4 KiB + `x-api-key` · 22 × Anthropic SSE

**v0.4.x · 2026-12-22** · [v0.12.2 ↗](docs/releases/v0.12.2.md#local-verification)

| API | p50 直結 | p50 Magpie-Rust | p99 直結 | p99 Magpie-Rust | スループット (直結) | スループット (Magpie-Rust) |
| --- | --- | --- | --- | --- | --- | --- |
| JSON | 35 µs | 87 µs (+51 µs) | 67 µs | 108 µs (+41 µs) | 39,300 req/s | 15,300 req/s |
| SSE | 201 µs | 285 µs (+82 µs) | 258 µs | 329 µs (+69 µs) | 23,000 req/s | 7,400 req/s |

既定値で 200 回の予熱後に 2000 回逐次測定。スループットは 32 並列で 5 秒間測定します。既定では 2 秒に 4096 種類（約 2000 件/秒）を超えると拒否されるため重複判定を無効にします。 `--duplicate-window-ms 0` · `duplicate_tracker_capacity`

v0.4.x · JSON +51 µs p50 · SSE +82 µs p50 · 15.3k / 7.4k req/s · RSS 3.6 → 5.6 MiB

```sh
cargo build --release --locked
cargo run --release --locked --example overhead -- target/release/magpie-rust
```

## 設定

設定の優先順位（高い順） — CLI → `MAGPIE_RUST_*` → `$MAGPIE_RUST_CONFIG` (`~/.config/magpie-rust/magpie-rust.env`, `KEY=VALUE`) · `magpie-rust serve --help`

| オプション | 環境変数 | 既定値 |
| --- | --- | --- |
| `--listen` | `MAGPIE_RUST_LISTEN` | `127.0.0.1:8787` |
| `--upstream` | `MAGPIE_RUST_UPSTREAM` | 必須 |
| `--max-request-bytes` | `MAGPIE_RUST_MAX_REQUEST_BYTES` | 1,048,576 |
| `--max-task-requests` | `MAGPIE_RUST_MAX_TASK_REQUESTS` | 32 |
| `--max-task-input-bytes` | `MAGPIE_RUST_MAX_TASK_INPUT_BYTES` | 8,388,608 |
| `--duplicate-window-ms` | `MAGPIE_RUST_DUPLICATE_WINDOW_MS` | 2,000 (0 で無効) |
| `--max-identical-requests` | `MAGPIE_RUST_MAX_IDENTICAL_REQUESTS` | 3 |
| `--max-attempts` | `MAGPIE_RUST_MAX_ATTEMPTS` | 1 |
| `--retries` | `MAGPIE_RUST_RETRIES` | 0 |

## プライバシーと制限

- stderr の JSON ログ（request、response_usage）にクエリ、本文、プロンプト、モデル出力、認証情報、生のタスク ID は残しません。
- 接続失敗、タイムアウト、HTTP 429/5xx、明示的な枠の超過（402/422）の場合のみ順に切り替えます。配信開始後や空の HTTP 200 では切り替えません。タイムアウト時も元のサーバーで処理済みの可能性があります。 POST 送信後の切替には --shared-idempotency と信頼済み接続先で共有する Idempotency-Key が必要です。
- 使用量の解析対象は非圧縮 JSON の先頭 1 MiB までです。SSE は各イベント最大 1 MiB で、圧縮時は unsupported_sse_encoding を返します。
- HTTP → `x-magpie-estimate-bytes`, `x-magpie-limit-bytes` · `X-Magpie-Task-Id` → `x-magpie-task-requests`, `x-magpie-task-input-bytes`
- HTTP 400 → `request_bytes_exceeded`, `task_requests_exceeded`, `task_input_bytes_exceeded`, `duplicate_request`, `duplicate_tracker_capacity`
- [简体中文](README.zh-CN.md)

## テスト

```sh
cargo test --offline --locked
```

依存関係の導入後はモデルやネット接続なしで実際のクライアントのリクエストを再生できます。 [`tests/gateway.rs`](tests/gateway.rs) · [`tests/clients.rs`](tests/clients.rs)

## 静的サイトと画像の再生成

[`site/`](site/index.html) · [`languages.js`](site/languages.js) · [GitHub Pages](.github/workflows/pages.yml) · [`assets/`](assets) · [`social-preview.png`](assets/social-preview.png)

外部フォント、外部スクリプト、トラッカーは使用していません。

[Image 2.5](assets) · [`brand/`](assets/brand) · `social-preview.png` · `demo-light.gif` · `demo-dark.gif`

- `python3 scripts/brand/hero.py`
- `python3 assets/brand/src/build.py` ([assets/brand](assets/brand/README.md))
- `python3 -I scripts/brand/demo.py target/release/magpie-rust assets/demo.svg`

## よくある質問（FAQ）

<details>
<summary><strong><code>magpie-rust connect</code> で Claude Code / Codex / OpenCode の既存設定は壊れませんか？元に戻す方法は？</strong></summary>

壊れません。設定を変更する前に各ファイルの無損失バックアップ `.magpie-rust.bak` と `.magpie-rust.json` マーカーを作成します（先にクライアントを終了してください）。`magpie-rust disconnect all` を実行すると元のバイト列をそのまま復元し、新規作成したファイルは削除します。接続後に手動編集があった場合は上書きせず警告します。

</details>

<details>
<summary><strong>OpenAI ↔ Anthropic のクロスプロトコル変換や 503 フェイルオーバーで API キーが混ざることはありますか？</strong></summary>

ありません。同一プロトコルのパススルーは元の `Authorization` または `x-api-key` をそのまま送信しますが、クロスプロトコル変換（`/bridge/v1/*`）や `503` 切替では他社の認証情報を転送しません。CLI／環境変数で指定する独立キー（`--anthropic-api-key` / `--openai-api-key`）のみを使用し、`magpie-rust.env`・`/api/status`・stderr ログには一切書き出しません。

</details>

<details>
<summary><strong>スマホ遮断スイッチにはクラウドサーバーやアカウントが必要ですか？</strong></summary>

不要です。すべて自宅や職場のローカル LAN 内 HTTPS（`companion.py` の `:9443`）で完結します。スマホで信頼されたローカル証明書と 120 秒間有効なワンタイム QR／リンクでペアリングし（24 時間 `HttpOnly` セッション、プロバイダキーはスマホに保存しません）、ゲートウェイ自体は `127.0.0.1:8787` に留まります。既定は読み取り専用で、`--control-dir` を明示したときのみ一時停止／再開が有効になります。

</details>

<details>
<summary><strong>Magpie と比べて、なぜ最小コアに絞っているのですか？</strong></summary>

Magpie-Rust は `6.7 MiB` の純 Rust シングルバイナリ（待機時 RAM `4.6 MiB`、JSON `+61 µs` p50）として、上流のモデル ID と `/v1/models` を無加工で通す安全層に特化しています。陳腐化しやすいモデルカタログ、プラグイン市場、MCP Hub、自動分類器を持たないことで保守負担と障害点を最小限に抑えています。

</details>

<details>
<summary><strong>ローカル拒否が 429 ではなく HTTP 400 なのはなぜですか？</strong></summary>

Claude Code・Codex・OpenCode は `429` を上流のレート制限と見なして自動リトライしたり理由を隠したりするためです。`400` と `x-should-retry: false` を返すことで即座に停止し、調整すべきフラグを明示できます。CLI バイナリ（`magpie-rust`）、設定ディレクトリ（`~/.config/magpie-rust/`）、`.magpie-rust.bak` バックアップはすべて統一され、旧設定は初回起動時に自動移行されます。

</details>

## ドキュメント一覧

| ドキュメント | 内容 |
| --- | --- |
| [リリースノート（`v0.12.2`）](docs/releases/v0.12.2.md) | 双方向ブリッジ、Responses SSE 検証、安全な 503 切替、署名済み Android APK |
| [変更履歴（CHANGELOG）](CHANGELOG.md) | バージョンごとの変更一覧 |
| [アーキテクチャ](docs/architecture.md) | リクエスト経路、ガードレール、ブリッジ境界、一時停止ゲート |
| [デプロイガイド](docs/deployment.md) | ビルド済みバイナリ、Docker Compose、ヘルスチェック、隔離オプション |
| [サポートマトリクス](docs/support-matrix.md) | 検証済みプラットフォーム、クライアント版本、機能カバレッジ |
| [Android 署名手順](mobile/android/SIGNING.md) | オフライン署名、固定証明書フィンガープリント、チェックサム検証 |
| [セキュリティポリシー](SECURITY.md) | 脅威モデル、認証情報境界、脆弱性報告窓口 |
| [コントリビュートガイド](CONTRIBUTING.md) | 開発フロー、コード規約、PR チェックリスト |

## コントリビュートとコミュニティ

新しい AI コーディングクライアントの接続アダプター追加、クロスプロトコル変換や SSE 境界ケースのテスト拡充、8 言語ドキュメントの改善など、PR を歓迎しています。

PR を作成する前にローカルで検証を実行してください：

```sh
cargo fmt --check && cargo test --locked
```

- 質問や運用事例の共有は [GitHub Discussions](https://github.com/wnzai/magpie-rust/discussions) へ。
- バグ報告や機能要望は [GitHub Issues](https://github.com/wnzai/magpie-rust/issues) へ。
- 詳しいガイドラインは [`CONTRIBUTING.md`](CONTRIBUTING.md) をご覧ください。

## 関連プロジェクトと謝辞

> **アップストリームへの謝辞：** 統合プランプール体験を切り開いた [@yetone](https://github.com/yetone) と 5.1万スターの **[yetone/magpie](https://github.com/yetone/magpie)** に深く感謝します。Magpie-Rust は独立した純 Rust 書き直しであり、17倍小型の `6.7 MiB` バイナリ、`5xx` 二重課金防止、タスク別ループ予算、スマホ緊急停止を提供します。

[@wnzai](https://github.com/wnzai) によるその他のツール：

- **[UnRattle](https://github.com/wnzai/unrattle)**（[unrattle.online](https://unrattle.online/)）— Anthropic Rattle（`.rt`）を数ミリ秒で慣用的な Rust Cargo プロジェクトに変換（ブラウザ WASM + オフライン CLI）。
- **[Curtain](https://github.com/wnzai/curtain)** — Computer Use エージェントが Mac 画面で見ている内容を可視化・マスキング。
- **[Parachute](https://github.com/wnzai/parachute)** — AI 送信前に機密テキストやスクリーンショットをローカルで自動マスキングし、隠しプロンプト注入を検出。
- **[PortaPlug](https://github.com/wnzai/portaplug)** — OpenAI/Codex プラグインを Claude Code・Cursor・OpenCode でシームレスに実行。

コミュニティ · [LINUX DO](https://linux.do/)

[他のツール ↗](https://github.com/wnzai) · [PixelPatch](https://github.com/wnzai/pixelpatch) · [Kerf3D](https://github.com/wnzai/kerf3d)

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

### **役に立ったら、ぜひ ⭐ Star で応援してください！**

[![Star Magpie-Rust](https://img.shields.io/github/stars/wnzai/magpie-rust?style=for-the-badge&color=2563EB&labelColor=0B0B0E&label=Star%20Magpie-Rust)](https://github.com/wnzai/magpie-rust)

<sub>MIT ライセンス · Pure Rust · テレメトリゼロ · 独立プロジェクト（yetone/magpie とは無関係） · <a href="https://github.com/wnzai">@wnzai</a></sub>

</div>

## ライセンス

[MIT](LICENSE)
