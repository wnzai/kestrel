<div align="center">

<img src="assets/logo-mark.svg" width="72" alt="Kestrel" />

# Kestrel

**Claude Code・OpenAI Codex・OpenCode 向けの超軽量ローカル Rust ゲートウェイ — [Magpie](https://github.com/yetone/magpie) の軽量シングルバイナリ代替。**

`3.90 MiB` 単一バイナリ · 待機 RAM `3.8 MiB` · JSON `+61 µs` / SSE `+91 µs` p50 *（v0.5.0 ローカル mock 実測ベースライン）* · モデル一覧ドリフトゼロ · テレメトリなし

[**公式サイト**](https://wnzai.github.io/kestrel/) · [Mac (.dmg)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-macos-arm64.dmg) · [Windows (.msi)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-windows-x64.msi) · [Linux (.AppImage)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-linux-x64.AppImage) · [Android (.apk)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-android-v0.6.0-vc9-release.apk) · [v0.6.0 リリースノート](docs/releases/v0.6.0.md) · [一時停止デモ（シミュレーション）](https://wnzai.github.io/kestrel/?lang=ja#live-demo)

[![Release v0.6.0](https://img.shields.io/badge/release-v0.6.0-0969da?style=flat-square)](https://github.com/wnzai/kestrel/releases/tag/v0.6.0) [![CI](https://github.com/wnzai/kestrel/actions/workflows/ci.yml/badge.svg)](https://github.com/wnzai/kestrel/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-57606a?style=flat-square)](LICENSE) [![GitHub Stars](https://img.shields.io/github/stars/wnzai/kestrel?style=flat-square)](https://github.com/wnzai/kestrel/stargazers)

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · **日本語** · [한국어](README.ko.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [Français](README.fr.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dashboard-ja-dark.png" />
  <img src="docs/screenshots/app-dashboard-ja-light.png" alt="Kestrel Desktop v0.6.0 の実画面：Claude Code・Codex・OpenCode の接続／解除ボタン、フェイルオーバー履歴、タスク別の上限、転送済みおよびローカル拒否リクエストを表示。" width="960" />
</picture>

<sub>Kestrel Desktop v0.6.0 の実画面キャプチャ（ライト／ダーク対応、ローカル mock 状態データで描画・有料 API 実通信ではありません）。Claude Code・Codex・OpenCode の可逆な接続／解除、タスク別上限、重複・上限超過のローカル遮断を表示しています。</sub>

</div>

### 主なハイライト

自前の API やバックアップ経路で **Claude Code**・**OpenAI Codex**・**OpenCode** を使い、重いプロキシ層を増やさずにローカルで確実な上限管理を行いたい開発者向けです：

- **OpenAI ↔ Anthropic 双方向プロトコル変換：** 同一プロトコル経路はそのまま透過転送し、明示的な `/bridge/v1/*` で Anthropic Messages ↔ OpenAI Chat Completions およびステートレス OpenAI Responses → Anthropic Messages を変換（JSON/SSE 対応、fail-closed、認証キー完全分離）。
- **タスク別上限＆無限ループ重複遮断：** 単一リクエスト本文バイト数、`X-Kestrel-Task-Id` ごとの回数・バイト上限、重複ウィンドウで暴走ループをローカル遮断（`HTTP 400` + `x-should-retry: false`）。
- **安全な冪等 503 自動フェイルオーバー：** 独立した宛先 API キー、`--shared-idempotency`、非空の `Idempotency-Key` が揃った場合のみ順序切替・クロスプロトコル `503` 切替を実行（ストリーム開始後は再試行しません）。
- **ワンクリック可逆接続／復元（`.kestrel.bak`）：** Claude Code・Codex・OpenCode を `127.0.0.1:8787` に一括配線し、`.kestrel.bak` へ自動バックアップ。`kestrel disconnect` でバイト単位に原状回復できます。
- **デスクトップトレイ＋スマホ遠隔ブレーカー：** Tauri 2 デスクトップ＆トレイに加え、LAN HTTPS PWA とオフライン正式署名 Android APK（`v0.6.0`）から新規リクエストを即座に一時停止（`HTTP 503`、処理中ターンは継続完了）。

### アーキテクチャ

```mermaid
flowchart LR
    Clients["Claude Code / OpenAI Codex / OpenCode"] -->|"127.0.0.1:8787"| Gateway["Kestrel ローカルゲートウェイ (127.0.0.1:8787：タスク上限 + 重複遮断 + 双方向プロトコル変換)"]
    Gateway -->|"透過転送 / 変換 / 安全な 503 切替"| Upstream["主 / バックアップ上流 API"]
    Control["デスクトップトレイ / Android 遠隔一時停止"] -.->|"一時停止 / 再開ゲート"| Gateway
```

### 比較表

| 比較項目 | 3 つのクライアント設定を手動編集 | 重量級プロキシ / [Magpie](https://github.com/yetone/magpie) | Kestrel（ローカル Rust ゲートウェイ） |
| --- | --- | --- | --- |
| **サイズ・単一バイナリ** | なし（設定ファイル 3 箇所が分散） | 多機能プロキシ基盤（モデルカタログ、プラグイン / MCP Hub 等） | **単一 Rust バイナリ（`3.90 MiB`・待機 RAM `3.8 MiB`・v0.5.0 mock `+61–91 µs` p50）** |
| **モデル一覧のドリフト** | クライアントごとに個別管理 | 独自カタログ／分類器が古くなるリスクあり | **ドリフトゼロ — 上流モデル ID と `/v1/models` をそのまま転送** |
| **OpenAI ↔ Anthropic 双方向変換** | 非対応（各クライアント固有 API に固定） | カタログ経由のマルチプロバイダー変換・ルーティング | **ステートレス双方向 Messages ↔ Chat ＆ Responses → Messages（`/bridge/v1/*`・fail-closed・キー分離）** |
| **タスク上限＆ループ遮断** | なし（暴走ループが直接上流へ到達） | プロキシ設定・プラグイン依存 | **単発／タスク別バイト・回数上限＋重複ウィンドウ遮断を標準搭載（`HTTP 400`）** |
| **安全な 503 フェイルオーバー** | 手動編集＆再起動 | プロキシ方針による自動切替／再試行 | **独立キー＋`--shared-idempotency`＋`Idempotency-Key` 条件付きの安全な順序／クロスプロトコル `503` 切替** |
| **可逆 `.kestrel.bak` 接続** | 3 ファイルを手編集、設定紛失リスクあり | 手動またはプロキシ固有のクライアント設定 | **ワンクリック `connect` / `disconnect`（`.kestrel.bak` 自動退避・バイト単位復元）＋ `kestrel doctor`** |
| **トレイ＆スマホ遠隔遮断** | CLI プロセスを手動終了 | Web UI / プロキシ管理画面 | **Tauri 2 デスクトップ＋トレイ＋LAN HTTPS PWA ＆正式署名 Android APK で遠隔一時停止** |

### 最短で試す手順

1. **デスクトップアプリ（v0.6.0）：** [macOS arm64 (.dmg)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-macos-arm64.dmg)・[Windows x64 (.msi)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-windows-x64.msi)・[Linux x64 (.AppImage)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-linux-x64.AppImage) をダウンロード（未署名のため [Releases](https://github.com/wnzai/kestrel/releases/tag/v0.6.0) の `SHA256SUMS.txt` を確認してください）。起動して `127.0.0.1:8787` 稼働を確認し、Claude Code・Codex・OpenCode の **接続** をクリック（いつでも **解除** で復元できます）。
2. **CLI（macOS arm64 / Linux x86_64）：**
   ```sh
   curl -fsSL https://raw.githubusercontent.com/wnzai/kestrel/v0.6.0/scripts/install.sh | sh -s -- v0.6.0
   kestrel init --upstream http://127.0.0.1:8080 && kestrel up
   kestrel connect codex && kestrel doctor   # 復元: kestrel disconnect codex && kestrel down
   ```
   *（Codex に既存のカスタムプロバイダーがある場合は `OPENAI_API_KEY` と共に `codex --profile kestrel` を使用します。）*
3. **AI エージェントに一文でセットアップを依頼：**
   > github.com/wnzai/kestrel から Kestrel を導入し、チェックサムを照合し、接続先とクライアントを私に確認して init と up を実行し、終了済みのクライアントを接続して、有料 API を使わず healthz と status で確認してください。

> [!NOTE]
> **一時停止シミュレーションと実リクエストの違い：** [公式サイトの一時停止／再開デモ](https://wnzai.github.io/kestrel/?lang=ja#live-demo)（および上記デスクトップ画像の mock 状態データ）は完全なシミュレーションであり、手元の端末へ接続したり外部通信を行ったりしません。ローカルの `127.0.0.1:8787` で `kestrel` を起動すると、**許可された実リクエスト**はクライアントの API キー（`x-api-key` または `Authorization`）のまま設定済み上流へ転送され、**上限超過・重複・一時停止中のリクエスト**は上流へ送らずローカルで拒否されます。

[公式サイト](https://wnzai.github.io/kestrel/?lang=ja) · [クイックスタート](#start) · [Kestrel Desktop](#desktop) · [トラブルシューティング](#help) · [実測結果](#performance) · [リリース](https://github.com/wnzai/kestrel/releases) · [議論](https://github.com/wnzai/kestrel/discussions) · [変更履歴](CHANGELOG.md) · [貢献ガイド](CONTRIBUTING.md) · [セキュリティ](SECURITY.md)

## [Magpie](https://github.com/yetone/magpie) よりも機能を絞った理由

モデル名と /v1/models を変更せず転送します。同期ずれを招く独自カタログ、プラグイン市場、MCP Hub、自動分類器はありません。通常は API 1 つで十分で、必要な場合だけプロトコル別に設定できます。

デスクトップと CLI は同じ接続設定を使います。クライアントを終了してから接続すると、各ファイルに .kestrel.bak と .kestrel.json が付きます。解除すると元のバイト列を復元し、新規ファイルは削除します。変更があれば手動で統合してください。doctor はポート、TCP 遅延と接続設定を確認します。隔離には --home DIR を使います。

```sh
kestrel init --upstream http://127.0.0.1:8080
kestrel connect all
kestrel doctor
kestrel serve --anthropic-upstream http://127.0.0.1:8081 --openai-upstream http://127.0.0.1:8082 --fallback http://127.0.0.1:8083,http://127.0.0.1:8084
```

`kestrel connect <claude|codex|opencode|all>` · `kestrel disconnect <claude|codex|opencode|all>` · `kestrel doctor --home DIR`

| CLI | 環境変数 | API |
| --- | --- | --- |
| `--anthropic-upstream` | `KESTREL_ANTHROPIC_UPSTREAM` | /v1/messages |
| `--openai-upstream` | `KESTREL_OPENAI_UPSTREAM` | /v1/responses · /v1/responses/* · /v1/chat/completions · /v1/models |
| `--fallback` | `KESTREL_FALLBACK_UPSTREAMS` | URL,URL |
| `--anthropic-api-key` | `KESTREL_ANTHROPIC_API_KEY` | Anthropic 転送専用の独立キー（CLI／環境変数のみ、`kestrel.env` には未保存） |
| `--openai-api-key` | `KESTREL_OPENAI_API_KEY` | OpenAI 転送専用の独立キー（CLI／環境変数のみ、`kestrel.env` には未保存） |
| `--shared-idempotency` | `KESTREL_SHARED_IDEMPOTENCY` | 非空の `Idempotency-Key` を持つ POST の安全フェイルオーバーを許可 |

接続失敗、タイムアウト、HTTP 429/5xx、明示的な枠の超過（402/422）の場合のみ順に切り替えます。配信開始後や空の HTTP 200 では切り替えません。タイムアウト時も元のサーバーで処理済みの可能性があります。 **信頼できる転送先のみ指定してください。各転送先に元の本文と Authorization または x-api-key が送られます。テレメトリはありません。** POST 送信後の切替には --shared-idempotency と信頼済み接続先で共有する Idempotency-Key が必要です。

`GET /kestrel/status` → `upstreams`, `current_upstream`, `failover_count`, `failovers` · [CLI / Desktop](docs/architecture.md) · [v0.6.0 リリースノート](docs/releases/v0.6.0.md)（双方向 Chat ↔ Messages とステートレス Responses 変換、SSE 検証、503 安全切替、正式署名 Android APK）


- **利用上限** — 本文のバイト数をリクエストごとに、合計バイト数と回数を X-Kestrel-Task-Id ごとに制限します。HTTP 400 の error.message に変更すべき引数を示し、reason、estimate、limit を返します。
- **重複の防止** — メソッド、パス、クエリ、認証情報、タスク、本文が同じリクエストが一定期間内の上限を超えると、転送前に拒否します（duplicate_request）。
- **JSON / SSE** — JSON と SSE はバイト順を維持します。ツールの差分がないまま tool_calls で終了した場合や転送先との接続が切れた場合はエラーで終了し、配信開始後は再試行しません。

> 上限はリクエスト数と本文のバイト数で判定します。出力バイト数と報告されたトークン数は統計専用です。推定値は請求額や削減額を示すものではありません。 再起動でリセットされ、最大 4096 タスクと 4096 件のダイジェストを保持します。組み込み認証と負荷分散はありません。



<a id="start"></a>

## クイックスタート

### 1. インストール

Linux x86_64 · macOS arm64 — 最新リリースを .sha256 で検証して ~/.local/bin にインストールします。

```sh
curl -fsSL https://raw.githubusercontent.com/wnzai/kestrel/main/scripts/install.sh | sh
kestrel --version
```

必要に応じて表示された `export PATH=...` で `~/.local/bin` を追加してください。バージョン指定は `... | sh -s -- v0.6.0`

Windows x86_64 — ZIP と .sha256 をダウンロードし、Get-FileHash で検証します。 [デプロイ手順](docs/deployment.md#install-a-github-release)

安定版 Rust と Cargo でソースからビルド — `cargo install --locked --git https://github.com/wnzai/kestrel`

### 2. 設定と起動

```sh
kestrel init --upstream https://api.anthropic.com   # or https://api.openai.com, or http://127.0.0.1:8080
kestrel serve
```

`kestrel init` は `~/.config/kestrel/kestrel.env` と同じ場所に Codex プロファイルと OpenCode 設定を作成し、次の手順を表示します。クライアントが `/v1/...` を送るため、ベース URL の末尾に `/v1` は不要です。`kestrel serve` はリクエストごとに JSON を 1 行 stderr に出力します。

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
cp ~/.config/kestrel/codex.config.toml "${CODEX_HOME:-$HOME/.codex}/kestrel.config.toml"
export OPENAI_API_KEY=sk-...
codex --profile kestrel
```

`codex.config.toml`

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

または以下の `provider.kestrel` をプロジェクトの `opencode.json` に統合します。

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

Codex と OpenCode には転送先で使えるモデルを `kestrel init --model <name>` で指定します。以下の各版でローカルモックへのツール呼び出しを含むストリーミングを確認しました。

2026-12-22 · Claude Code 2.1.332 · codex-cli 0.179.0 · opencode 1.19.6 · [`tests/clients.rs`](tests/clients.rs)

### タスク別の上限

`X-Kestrel-Task-Id` · 1–64 · `A-Za-z0-9._-` — タスクは ID と認証情報で区別します。ID がなくても本文上限と重複判定は有効です。ヘッダーは 1 回だけ送信してください。

| CLI | X-Kestrel-Task-Id |
| --- | --- |
| Claude Code | `export ANTHROPIC_CUSTOM_HEADERS='X-Kestrel-Task-Id: refactor-42'` |
| Codex | `[model_providers.kestrel]`: `http_headers = { "X-Kestrel-Task-Id" = "refactor-42" }` |
| OpenCode | `provider.kestrel.options`: `"headers": { "X-Kestrel-Task-Id": "refactor-42" }` |

### Docker

Compose はホストのループバック（127.0.0.1:8787）にのみ公開します。コンテナから届く転送先を指定し、外部公開前に認証と TLS を追加してください。

```sh
git clone https://github.com/wnzai/kestrel.git && cd kestrel
KESTREL_UPSTREAM=https://api.anthropic.com docker compose up --build
curl --fail http://127.0.0.1:8787/healthz
```

[デプロイ手順](docs/deployment.md) · [対応環境](docs/support-matrix.md) · [仕組み](docs/architecture.md)

<a id="desktop"></a>

## Kestrel Desktop

[`app/`](app/) — Tauri 2 から同じ kestrel を起動・停止し、kestrel init と同じ設定を書き込めます。接続コマンドのコピーや上限と重複判定期間の変更も可能です。毎秒 GET /kestrel/status でタスク別の利用状況、接続状態、p50/p99 レイテンシ、最近のリクエストを取得し、拒否したものは理由付きで赤く表示します。テーマは OS に連動し、上部で 8 言語を選べます。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dashboard-dark.png" />
  <img src="docs/screenshots/app-dashboard-light.png" alt="Kestrel Desktop · ダッシュボード" width="900" />
</picture>

[Kestrel Desktop v0.6.0](https://github.com/wnzai/kestrel/releases/tag/v0.6.0) · macOS arm64 (`.dmg`) · Windows x64 (`.msi`, `.exe`) · Linux x64 (`.AppImage`, `.deb`)

インストーラーは未署名のため、macOS Gatekeeper や Windows SmartScreen で警告が表示される場合があります。

### ローカルビルド

```sh
cargo build --release --locked
mkdir -p app/src-tauri/binaries
cp target/release/kestrel "app/src-tauri/binaries/kestrel-$(rustc -vV | sed -n 's/host: //p')"
cd app && npm ci && npx tauri build
```

`npm test` (Vitest) · `npm run screenshots` — 画面を開かずに UI を確認します。後者はモックデータを使うヘッドレス Chrome です。実バイナリの初期化、起動、状態取得、停止は `app/src-tauri` で `cargo test` を実行します。

### `GET /kestrel/status`

クライアントと `Host` の両方がループバックの場合のみ許可し、それ以外は DNS リバインディング対策で `403` を返します。キー、本文、クエリ、モデル出力は含みません。TCP 検査は 10 秒ごと、レイテンシは転送分のみ、履歴は直近 200 件です。

- `version`, `uptime_s`, `config` (`listen`, `upstream`, 利用上限)
- `upstream` → `reachable`, `target`, `connect_ms`, `error`
- `latency` → `samples`, `p50_ms`, `p99_ms`
- `tasks` → ID → `requests`, `input_bytes` (`used` / `limit` / `remaining`), `output_bytes`, `model_tokens`
- `recent_requests` → `method`, `path`, `status`, `duration_ms`, `blocked`, `reason`, `task`

<a id="help"></a>

## トラブルシューティング

クライアントは 429 をレート制限と解釈して再試行したり理由を隠したりするため、拒否時は 400 を使います。 `x-should-retry: false` · HTTP 400 / 502

| stderr / HTTP | 原因と対処 |
| --- | --- |
| `kestrel: no upstream configured. Run kestrel init --upstream <URL> ...` | 設定がありません。 `kestrel init --upstream <URL>` · `KESTREL_UPSTREAM` |
| `kestrel: 127.0.0.1:8787 is already in use, probably by another kestrel ...` | ポート使用中。使用中のプロセスを停止するか、ポートとクライアント URL を変更します。 `--listen 127.0.0.1:<port>` |
| `drop the trailing /v1: clients already send /v1/... paths` | 末尾の `/v1` を削除します。 `--upstream` |
| `upstream_unreachable` · stderr → `502 Kestrel: could not connect to the upstream ...` | 転送先を起動するか URL を修正します。接続再試行の例 `--upstream` · `--retries 2 --max-attempts 3` |
| `400 Kestrel: request body is N bytes, over the per-request limit of 1048576 ...` | 会話を要約するか上限を上げます（Claude Code の初回だけで約 90 KB）。 `--max-request-bytes` ≤ 64 MiB |
| `400 Kestrel: this task already used its 32 requests ...` / `... over its limit of ...` | タスク上限に達しました。新しい ID を使うか上限を上げます。 `X-Kestrel-Task-Id` · `--max-task-requests` / `--max-task-input-bytes` |
| `400 Kestrel: identical request #4 inside the duplicate window ...` | 2 秒で同じ本文を 4 回受信。再試行ループを調べ、上限を上げるか検査を無効にします。 `--max-identical-requests` / `--duplicate-window-ms 0` |
| `400 Kestrel: X-Kestrel-Task-Id must be sent once, as 1-64 characters ...` | ヘッダーの値と重複を確認します。 `X-Kestrel-Task-Id` · 1–64 · `A-Za-z0-9._-` |

<a id="performance"></a>

## 実測結果

Apple M5 で即時応答するローカルモックを使用。モデル処理時間は含みません。図は処理の概略です。 リリースビルドで同一プロセス内のモックに直接または Kestrel 経由で接続した 3 回の中央値です。各 SSE イベントは個別のチャンクです。

Apple M5 (10 コア) · macOS 26.5 · 4 KiB + `x-api-key` · 22 × Anthropic SSE

**v0.4.x · 2026-12-22** · [v0.6.0 ↗](docs/releases/v0.6.0.md#local-verification)

| API | p50 直結 | p50 Kestrel | p99 直結 | p99 Kestrel | スループット (直結) | スループット (Kestrel) |
| --- | --- | --- | --- | --- | --- | --- |
| JSON | 35 µs | 87 µs (+51 µs) | 67 µs | 108 µs (+41 µs) | 39,300 req/s | 15,300 req/s |
| SSE | 201 µs | 285 µs (+82 µs) | 258 µs | 329 µs (+69 µs) | 23,000 req/s | 7,400 req/s |

既定値で 200 回の予熱後に 2000 回逐次測定。スループットは 32 並列で 5 秒間測定します。既定では 2 秒に 4096 種類（約 2000 件/秒）を超えると拒否されるため重複判定を無効にします。 `--duplicate-window-ms 0` · `duplicate_tracker_capacity`

v0.4.x · JSON +51 µs p50 · SSE +82 µs p50 · 15.3k / 7.4k req/s · RSS 3.6 → 5.8 MiB

```sh
cargo build --release --locked
cargo run --release --locked --example overhead -- target/release/kestrel
```

## 設定

設定の優先順位（高い順） — CLI → `KESTREL_*` → `$KESTREL_CONFIG` (`~/.config/kestrel/kestrel.env`, `KEY=VALUE`) · `kestrel serve --help`

| オプション | 環境変数 | 既定値 |
| --- | --- | --- |
| `--listen` | `KESTREL_LISTEN` | `127.0.0.1:8787` |
| `--upstream` | `KESTREL_UPSTREAM` | 必須 |
| `--max-request-bytes` | `KESTREL_MAX_REQUEST_BYTES` | 1,048,576 |
| `--max-task-requests` | `KESTREL_MAX_TASK_REQUESTS` | 32 |
| `--max-task-input-bytes` | `KESTREL_MAX_TASK_INPUT_BYTES` | 8,388,608 |
| `--duplicate-window-ms` | `KESTREL_DUPLICATE_WINDOW_MS` | 2,000 (0 で無効) |
| `--max-identical-requests` | `KESTREL_MAX_IDENTICAL_REQUESTS` | 3 |
| `--max-attempts` | `KESTREL_MAX_ATTEMPTS` | 1 |
| `--retries` | `KESTREL_RETRIES` | 0 |

## プライバシーと制限

- stderr の JSON ログ（request、response_usage）にクエリ、本文、プロンプト、モデル出力、認証情報、生のタスク ID は残しません。
- 接続失敗、タイムアウト、HTTP 429/5xx、明示的な枠の超過（402/422）の場合のみ順に切り替えます。配信開始後や空の HTTP 200 では切り替えません。タイムアウト時も元のサーバーで処理済みの可能性があります。 POST 送信後の切替には --shared-idempotency と信頼済み接続先で共有する Idempotency-Key が必要です。
- 使用量の解析対象は非圧縮 JSON の先頭 1 MiB までです。SSE は各イベント最大 1 MiB で、圧縮時は unsupported_sse_encoding を返します。
- HTTP → `x-kestrel-estimate-bytes`, `x-kestrel-limit-bytes` · `X-Kestrel-Task-Id` → `x-kestrel-task-requests`, `x-kestrel-task-input-bytes`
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

[Image 2.5](assets) · `icon.png` · `hero-light.webp` · `hero-dark.webp` · `social-preview.png` · `desktop-demo.gif`

- `python3 scripts/brand/hero.py`
- `sh scripts/brand/export.sh` (Chrome)
- `python3 -I scripts/brand/demo.py target/release/kestrel assets/demo.svg`

[MIT](LICENSE)
