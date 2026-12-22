<div align="center">

<img src="assets/logo-mark.svg" width="72" alt="Kestrel" />

# Kestrel

**Ultra-light local Rust gateway built for Claude Code, OpenAI Codex, and OpenCode — a lightweight single-binary alternative to [Magpie](https://github.com/yetone/magpie).**

`3.90 MiB` single binary · `3.8 MiB` idle RAM · `+61 µs` JSON / `+91 µs` SSE p50 *(v0.5.0 local mock baseline)* · Zero model catalog drift · Zero telemetry

[**Official Website**](https://wnzai.github.io/kestrel/) · [Download Mac (.dmg)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-macos-arm64.dmg) · [Windows (.msi)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-windows-x64.msi) · [Linux (.AppImage)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-linux-x64.AppImage) · [Android (.apk)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-android-v0.6.0-vc9-release.apk) · [v0.6.0 Release Notes](docs/releases/v0.6.0.md) · [Pause Demo (Simulated)](https://wnzai.github.io/kestrel/?lang=en#live-demo)

[![Release v0.6.0](https://img.shields.io/badge/release-v0.6.0-0969da?style=flat-square)](https://github.com/wnzai/kestrel/releases/tag/v0.6.0) [![CI](https://github.com/wnzai/kestrel/actions/workflows/ci.yml/badge.svg)](https://github.com/wnzai/kestrel/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-57606a?style=flat-square)](LICENSE) [![GitHub Stars](https://img.shields.io/github/stars/wnzai/kestrel?style=flat-square)](https://github.com/wnzai/kestrel/stargazers)

**English** · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [Français](README.fr.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dashboard-dark.png" />
  <img src="docs/screenshots/app-dashboard-light.png" alt="Kestrel Desktop v0.6.0 real UI showing reversible Claude Code, Codex, and OpenCode wiring, failover history, per-task budgets, and recent forwarded or locally blocked requests." width="960" />
</picture>

<sub>Kestrel Desktop v0.6.0 real UI (light &amp; dark, rendered with local mock status data — not a live paid provider run). Shows reversible Connect/Disconnect for Claude Code, Codex, and OpenCode, per-task budgets, and locally blocked duplicate/over-budget requests.</sub>

</div>

### Highlights at a glance

Built for developers running **Claude Code**, **OpenAI Codex**, and **OpenCode** against their own upstream APIs or backups who want local guardrails without maintaining a heavy proxy stack:

- **OpenAI ↔ Anthropic bidirectional protocol bridges:** Same-protocol routes pass through unchanged; explicit `/bridge/v1/*` routes translate Anthropic Messages ↔ OpenAI Chat Completions and stateless OpenAI Responses → Anthropic Messages (JSON & SSE, fail-closed, strict credential isolation).
- **Per-task budgets & anti-loop duplicate blocking:** Cap request-body bytes, per-`X-Kestrel-Task-Id` request/byte quotas, and repeated identical requests inside a configurable time window (`HTTP 400`, `x-should-retry: false`) before runaway loops burn quota.
- **Safe idempotent 503 failover:** Ordered fallback and opt-in cross-protocol `503` failover only with independent target keys (`--anthropic-api-key` / `--openai-api-key`), `--shared-idempotency`, and a non-empty `Idempotency-Key` — never after streaming starts.
- **One-click reversible wiring (`.kestrel.bak`):** Route Claude Code, Codex, and OpenCode through `127.0.0.1:8787` with automatic `.kestrel.bak` backups and byte-exact `kestrel disconnect` restore.
- **Desktop tray + mobile remote circuit-breaker:** Tauri 2 desktop app & tray menu plus LAN HTTPS PWA and offline release-signed Android APK (`v0.6.0`) to pause new requests locally (`HTTP 503`) while letting in-flight turns finish.

### Architecture

```mermaid
flowchart LR
    Clients["Claude Code / OpenAI Codex / OpenCode"] -->|"127.0.0.1:8787"| Gateway["Kestrel Local Gateway (127.0.0.1:8787: Per-task Budgets + Anti-loop + OpenAI ↔ Anthropic)"]
    Gateway -->|"Forward / Safe 503 Failover"| Upstream["Primary / Backup Upstream APIs"]
    Control["Desktop Tray / Android Remote Pause"] -.->|"Pause / Resume Gate"| Gateway
```

### How Kestrel compares

| Capability | Manual 3-client configs | Heavy proxy / [Magpie](https://github.com/yetone/magpie) | Kestrel (local Rust gateway) |
| --- | --- | --- | --- |
| **Footprint & binary** | None (3 separate config files) | Full-featured proxy stack (catalog, plugins / MCP Hub, extra services) | **Single Rust binary (`3.90 MiB`, `3.8 MiB` idle RAM, `+61–91 µs` p50 in v0.5.0 mock)** |
| **Model catalog drift** | Managed per client | Maintains a separate model catalog / classifier that can drift | **Zero drift — forwards upstream model IDs & `/v1/models` unchanged** |
| **OpenAI ↔ Anthropic bridge** | None (each client locked to native API) | Multi-provider routing & translation via catalog | **Bidirectional Messages ↔ Chat & stateless Responses → Messages (`/bridge/v1/*`, fail-closed, isolated keys)** |
| **Task budgets & anti-loop** | None (loops hit upstream directly) | Depends on proxy plugins or external setup | **Built-in per-request & per-task byte/count caps + duplicate-window blocker (`HTTP 400`)** |
| **Safe 503 failover** | Manual edit & restart | Automatic provider routing / retries | **Ordered fallback & opt-in cross-protocol `503` failover gated by `--shared-idempotency` + `Idempotency-Key`** |
| **Reversible client wiring** | Hand-edit 3 files; easy to lose settings | Manual or proxy-specific client configuration | **1-click `connect` / `disconnect` with `.kestrel.bak` backup & byte-exact restore + `kestrel doctor`** |
| **Desktop tray & remote kill-switch** | Stop CLI processes manually | Web dashboard / proxy UI | **Tauri 2 Desktop + system tray + LAN HTTPS PWA & signed Android APK remote pause** |

### Shortest path to try Kestrel

1. **Desktop app (v0.6.0):** Download [macOS arm64 (.dmg)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-macos-arm64.dmg), [Windows x64 (.msi)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-windows-x64.msi), or [Linux x64 (.AppImage)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-desktop-linux-x64.AppImage) (unsigned installers; verify `SHA256SUMS.txt` on [Releases](https://github.com/wnzai/kestrel/releases/tag/v0.6.0)). Open Kestrel Desktop, confirm `Running on 127.0.0.1:8787`, and click **Connect** for Claude Code, Codex, or OpenCode (click **Disconnect** anytime to restore).
2. **CLI (macOS arm64 / Linux x86_64):**
   ```sh
   curl -fsSL https://raw.githubusercontent.com/wnzai/kestrel/v0.6.0/scripts/install.sh | sh -s -- v0.6.0
   kestrel init --upstream http://127.0.0.1:8080 && kestrel up
   kestrel connect codex && kestrel doctor   # reversible: kestrel disconnect codex && kestrel down
   ```
   *(If Codex already has a custom provider, use `codex --profile kestrel` with `OPENAI_API_KEY`.)*
3. **One-sentence setup with your AI agent:**
   > Install Kestrel from github.com/wnzai/kestrel, verify the release checksum, ask for my upstream and client, run init and up, connect the closed client, then verify healthz and status without making a paid request.

> [!NOTE]
> **Simulated pause demo vs. real requests:** The [interactive Pause & Resume demo on the website](https://wnzai.github.io/kestrel/?lang=en#live-demo) (and the mock status data in the Desktop capture above) runs purely as simulation — it never connects to your computer or sends network requests. When you run `kestrel` locally on `127.0.0.1:8787`, **allowed requests** are forwarded to your configured upstream with your client's API key (`x-api-key` or `Authorization`), while **over-budget, duplicate, or paused requests** are blocked locally without calling the upstream.

[Website](https://wnzai.github.io/kestrel/?lang=en) · [Quick start](#quick-start) · [Desktop app](#desktop-app) · [Troubleshooting](#troubleshooting) · [Overhead](#overhead) · [Releases](https://github.com/wnzai/kestrel/releases) · [Discussions](https://github.com/wnzai/kestrel/discussions) · [Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

## Why a smaller scope than [Magpie](https://github.com/yetone/magpie)?

Kestrel forwards model names and /v1/models unchanged. It maintains no catalog that could drift, plugin marketplace, MCP Hub or automatic classifier. One API is enough by default. Override routes by protocol only when needed.

Desktop and the CLI use the same endpoint overrides. Close clients first. Connect backs up each file to .kestrel.bak and writes a .kestrel.json marker. Disconnect restores original bytes or removes a newly created file. If a file changed, reconcile edits manually. Doctor checks the port, TCP latency and client wiring. Use --home DIR for an isolated setup.

```sh
kestrel init --upstream http://127.0.0.1:8080
kestrel connect all
kestrel doctor
kestrel serve --anthropic-upstream http://127.0.0.1:8081 --openai-upstream http://127.0.0.1:8082 --fallback http://127.0.0.1:8083,http://127.0.0.1:8084
```

`kestrel connect <claude|codex|opencode|all>` · `kestrel disconnect <claude|codex|opencode|all>` · `kestrel doctor --home DIR`

| CLI | Environment variable | API |
| --- | --- | --- |
| `--anthropic-upstream` | `KESTREL_ANTHROPIC_UPSTREAM` | /v1/messages |
| `--openai-upstream` | `KESTREL_OPENAI_UPSTREAM` | /v1/responses · /v1/responses/* · /v1/chat/completions · /v1/models |
| `--fallback` | `KESTREL_FALLBACK_UPSTREAMS` | URL,URL |
| `--anthropic-api-key` | `KESTREL_ANTHROPIC_API_KEY` | Independent key used only when forwarding to Anthropic (CLI/env only, never written to `kestrel.env`) |
| `--openai-api-key` | `KESTREL_OPENAI_API_KEY` | Independent key used only when forwarding to OpenAI (CLI/env only, never written to `kestrel.env`) |
| `--shared-idempotency` | `KESTREL_SHARED_IDEMPOTENCY` | Opt-in flag allowing POST failover when the request carries a non-empty `Idempotency-Key` |

Backups are tried in order only on connection failure, timeout, HTTP 429/5xx or explicit quota exhaustion (402/422). Never after streaming starts or on an empty HTTP 200. A timeout can still mean the first server processed the request. **Only configure trusted destinations. Same-protocol targets receive the original body and Authorization or x-api-key; cross-protocol bridges and failover never forward one provider's credentials to another provider. No telemetry.** After dispatch, POST failover requires `--shared-idempotency` and a non-empty `Idempotency-Key` shared across trusted targets.

### Cross-protocol bridges & safe 503 failover

Same-protocol paths (`/v1/messages`, `/v1/chat/completions`, `/v1/responses`, `/v1/responses/*`) pass through unchanged to their matching upstream, preserving all provider-native parameters (such as `previous_response_id`, `store`, `reasoning`, and server-side tools).

When you need explicit protocol translation or cross-protocol 503 failover:

- **Explicit bridge routes (fail-closed, stateless JSON & SSE):**
  - `POST /bridge/v1/messages`: Anthropic Messages → OpenAI Chat Completions (text & parallel tool calls).
  - `POST /bridge/v1/chat/completions`: OpenAI Chat Completions → Anthropic Messages (text, parallel tool calls, merged `tool_result` turns).
  - `POST /bridge/v1/responses`: OpenAI Responses API → Anthropic Messages (stateless text, `instructions`/leading `developer`/`system`, `function` tools, parallel `function_call`/`function_call_output`, Responses SSE lifecycle `response.created` → `response.completed`/`response.incomplete`).
- **Explicit rejections (never silently dropped):** `/bridge/v1/responses` and `/bridge/v1/responses/*` reject stateful operations (`previous_response_id`, `conversation`, `store: true`, `background: true`, `item_reference`, and retrieve/delete/cancel sub-resources), server-side/built-in tools (such as `web_search_preview`), `reasoning` options/items, `strict: true` schemas, structured `text.format` / `verbosity`, and media blocks with `400` (`x-should-retry: false`).
- **Credential isolation:** `/bridge/v1/chat/completions` and `/bridge/v1/responses` never forward OpenAI `Authorization: Bearer` headers to Anthropic; they require `--anthropic-api-key` (`KESTREL_ANTHROPIC_API_KEY`) or an explicit `x-api-key` header (otherwise `401`). API keys are never written to `kestrel.env`, `/kestrel/status`, or stderr logs.
- **Cross-protocol 503 failover:** On `503` (or other pre-stream retryable failures), Kestrel can fail over `/v1/chat/completions` → Anthropic `/v1/messages`, `/v1/messages` → OpenAI `/v1/chat/completions`, and stateless `/v1/responses` → Anthropic `/v1/messages` **only when** all of the following hold: an alternate upstream URL is configured, its independent API key (`--anthropic-api-key` / `--openai-api-key`) is configured, `--shared-idempotency` is enabled, the request includes a non-empty `Idempotency-Key`, and the request is statelessly translatable. Stateful or non-equivalent `/v1/responses` requests never silently fail over and return the upstream `503`.

```sh
# Example: OpenAI primary with safe cross-protocol failover to Anthropic
KESTREL_ANTHROPIC_API_KEY="$ANTHROPIC_API_KEY" \
kestrel serve \
  --upstream https://api.openai.com \
  --openai-upstream https://api.openai.com \
  --anthropic-upstream https://api.anthropic.com \
  --shared-idempotency
```

`GET /kestrel/status` → `upstreams`, `current_upstream`, `failover_count`, `failovers` · [CLI / Desktop](docs/architecture.md) · [v0.6.0 release notes](docs/releases/v0.6.0.md) (bidirectional Chat ↔ Messages & stateless Responses bridges, SSE checks, safe 503 failover, and release-signed Android Companion APK)


- **Local only by default.** It binds to `127.0.0.1:8787`, runs as a single binary, and needs no GUI. It never starts a model.
- **Budget guardrails.** It sets per-request and per-task caps on request-body bytes and request count, and over-budget requests get a `400` whose `error.message` says which flag to change, plus `reason`, `estimate`, and `limit`.
- **Duplicate blocking.** Identical requests that repeat inside a time window are rejected before they reach the upstream.
- **Stream protection.** SSE events are forwarded in their original byte order. Empty `tool_calls` completions on Chat, Responses API SSE lifecycle violations or EOF truncation before a terminal event (`response.completed`/`incomplete`/`failed`/`cancelled`), malformed bridged tool JSON, and upstream disconnects end the stream with an error and `complete: false` instead of a silent success.

> Kestrel measures **request-body bytes**, plus model tokens when the upstream reports them. These are usage estimates for guardrails. They are not a bill or a cost figure.

By default Kestrel listens on loopback only and never logs full prompts or request bodies.



## Quick start

Kestrel sits between your coding agent and one upstream API. Three steps get it running.

### 1. Install

On Linux x86_64 or macOS arm64, this downloads the latest [GitHub Release](https://github.com/wnzai/kestrel/releases), checks its `.sha256`, and installs to `~/.local/bin`:

```sh
curl -fsSL https://raw.githubusercontent.com/wnzai/kestrel/main/scripts/install.sh | sh
kestrel --version
```

If the installer says `~/.local/bin` is not on your `PATH`, run the `export PATH=...` line it prints. To pin a version, pass the tag: `... | sh -s -- v0.6.0`. Windows: download the `.zip` from the release and follow [deployment](docs/deployment.md#install-a-github-release). From source: `cargo install --locked --git https://github.com/wnzai/kestrel`.

### 2. Configure and start

```sh
kestrel init --upstream https://api.anthropic.com   # or https://api.openai.com, or http://127.0.0.1:8080
kestrel serve
```

`kestrel init` writes `~/.config/kestrel/kestrel.env` plus a Codex profile and an OpenCode config next to it, and prints the next steps. Use the upstream's base URL **without** `/v1`: clients already send `/v1/...` paths. `kestrel serve` listens on `http://127.0.0.1:8787` and logs one JSON line per request to stderr. Check it with `curl http://127.0.0.1:8787/healthz`.

Use the default upstream for all clients, or choose protocol-specific endpoints as shown above. Separate instances are optional.

### 3. Point your agent at Kestrel

Only configure trusted destinations. Each attempted server receives the original body and Authorization or x-api-key. No telemetry.

**Claude Code** (Anthropic Messages API, `x-api-key`):

```sh
export ANTHROPIC_BASE_URL=http://127.0.0.1:8787
export ANTHROPIC_API_KEY=sk-ant-...        # sent as x-api-key
claude
```

**Codex** (OpenAI Responses API, `Authorization: Bearer`). `kestrel init` wrote the profile, so copy it into Codex's config directory:

```sh
cp ~/.config/kestrel/codex.config.toml "${CODEX_HOME:-$HOME/.codex}/kestrel.config.toml"
export OPENAI_API_KEY=sk-...
codex --profile kestrel
```

The profile contains:

```toml
model = "gpt-5.5"
model_provider = "kestrel"

[model_providers.kestrel]
name = "Kestrel"
base_url = "http://127.0.0.1:8787/v1"
env_key = "OPENAI_API_KEY"
wire_api = "responses"
```

**OpenCode** (OpenAI Chat Completions, `Authorization: Bearer`):

```sh
export OPENAI_API_KEY=sk-...
OPENCODE_CONFIG=~/.config/kestrel/opencode.json opencode
```

Or merge its `provider.kestrel` block into your project's `opencode.json`:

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

Pass `kestrel init --model <name>` to write a different model into the Codex and OpenCode files. The model must be one your upstream serves.

These setups were checked against Claude Code 2.1.332, codex-cli 0.179.0, and opencode 1.19.6 on 2026-12-22, each running a streamed turn with a tool call through Kestrel to a local mock. Their captured requests are replayed in [`tests/clients.rs`](tests/clients.rs).

### Per-task budgets

Budgets on request count and total bytes apply per `X-Kestrel-Task-Id` header (1-64 characters of `A-Za-z0-9._-`). Each client can send one:

| Client | How to add the header |
| --- | --- |
| Claude Code | `export ANTHROPIC_CUSTOM_HEADERS='X-Kestrel-Task-Id: refactor-42'` |
| Codex | in the profile's `[model_providers.kestrel]`: `http_headers = { "X-Kestrel-Task-Id" = "refactor-42" }` |
| OpenCode | in `provider.kestrel.options`: `"headers": { "X-Kestrel-Task-Id": "refactor-42" }` |

Tasks are isolated by the ID together with the client credentials. The per-request byte limit and duplicate blocking apply to every request, with or without a task ID.

### Docker

Compose publishes the gateway on host loopback `127.0.0.1:8787` only:

```sh
git clone https://github.com/wnzai/kestrel.git && cd kestrel
KESTREL_UPSTREAM=https://api.anthropic.com docker compose up --build
curl --fail http://127.0.0.1:8787/healthz
```

See [deployment](docs/deployment.md) for release installation, containers, and health checks, [support matrix](docs/support-matrix.md) for platform coverage, and [architecture](docs/architecture.md) for the request path.

## Desktop app

Kestrel Desktop (`app/`, Tauri 2) wraps the same `kestrel` binary. It starts and stops the gateway, writes the config the way `kestrel init` does, shows copyable setup commands for Claude Code, Codex and OpenCode, and edits budgets and the duplicate window. The dashboard polls the gateway's local `GET /kestrel/status` every second: per-task budget bars, upstream reachability, p50/p99 latency, and recent requests with blocked ones in red and their reason. It follows the system light/dark theme and language (eight languages, switchable in the header).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dashboard-dark.png" />
  <img src="docs/screenshots/app-dashboard-light.png" alt="Kestrel Desktop dashboard: upstream reachable, latency p50 and p99, three task budget bars with one full, and a request list with two blocked requests highlighted in red with their reasons." width="900" />
</picture>

[Kestrel Desktop v0.6.0](https://github.com/wnzai/kestrel/releases/tag/v0.6.0) is available for macOS arm64 (`.dmg`), Windows x64 (`.msi` and setup `.exe`) and Linux x64 (`.AppImage` and `.deb`). The desktop installers are unsigned (macOS Gatekeeper and Windows SmartScreen may show warnings). The [Android Companion APK (`v0.6.0`, `versionCode=9`)](https://github.com/wnzai/kestrel/releases/download/v0.6.0/kestrel-android-v0.6.0-vc9-release.apk) is offline release-signed with a pinned certificate (see [`mobile/android/SIGNING.md`](mobile/android/SIGNING.md)). To build Desktop locally:

```sh
cargo build --release --locked
mkdir -p app/src-tauri/binaries
cp target/release/kestrel "app/src-tauri/binaries/kestrel-$(rustc -vV | sed -n 's/host: //p')"
cd app && npm ci && npx tauri build
```

`npm test` (vitest) and `npm run screenshots` (headless Chrome with mock status data) test the UI without opening a window; `cargo test` in `app/src-tauri` drives the real binary through init, start, status and stop.

### Status API

`GET /kestrel/status` answers only loopback clients with a loopback `Host` header (other requests get `403`, which also blocks DNS-rebinding pages). It returns `version`, `uptime_s`, `config` (listen address, upstream and every budget setting), `upstream` (`reachable`, `target`, `connect_ms`, `error`, from a TCP probe every 10 s), `latency` (`samples`, `p50_ms`, `p99_ms` of forwarded requests), `tasks` (per task ID: `requests` and `input_bytes` as `used` / `limit` / `remaining`, plus `output_bytes` and `model_tokens`), and `recent_requests` (the last 200: `method`, `path` without query string, `status`, `duration_ms`, `blocked`, `reason`, `task`). It never contains API keys, request bodies, query strings, or model text.

## Troubleshooting

Every message below is what Kestrel prints. Rejections reach the client as HTTP `400` (or `502` for upstream failures) with `x-should-retry: false`, so Claude Code, Codex, and OpenCode show the message and stop instead of retrying.

| You see | Cause | Fix |
| --- | --- | --- |
| `kestrel: no upstream configured. Run kestrel init --upstream <URL> ...` | No config file, `--upstream`, or `KESTREL_UPSTREAM` | Run `kestrel init --upstream <URL>` |
| `kestrel: 127.0.0.1:8787 is already in use, probably by another kestrel ...` | Port taken | Stop the other process or pass `--listen 127.0.0.1:<port>` (then update the client base URL) |
| `drop the trailing /v1: clients already send /v1/... paths` | `--upstream` ended in `/v1` | Use the base URL it suggests |
| stderr `upstream_unreachable` at start; client shows `502 Kestrel: could not connect to the upstream ...` | Upstream down or wrong URL | Start the upstream or fix `--upstream`. Add `--retries 2 --max-attempts 3` to retry connection failures |
| `400 Kestrel: request body is N bytes, over the per-request limit of 1048576 ...` | Long conversation exceeded `--max-request-bytes` (Claude Code's first turn is already about 90 KB) | Raise `--max-request-bytes` (up to 64 MiB), or compact the conversation |
| `400 Kestrel: this task already used its 32 requests ...` / `... over its limit of ...` | Task budget used up | Start a new `X-Kestrel-Task-Id`, or raise `--max-task-requests` / `--max-task-input-bytes` |
| `400 Kestrel: identical request #4 inside the duplicate window ...` | The client sent the same body 4 times in 2 s, usually a retry loop | Investigate the loop. Raise `--max-identical-requests`, or set `--duplicate-window-ms 0` to disable |
| `400 Kestrel: X-Kestrel-Task-Id must be sent once, as 1-64 characters ...` | Bad task header | Fix the header value |

## Overhead

Measured on an Apple M5 (10 cores), macOS 26.5, historical v0.4.x release build, against an in-process mock upstream that replies instantly. Each request carries a 4 KiB body with `x-api-key`. The streaming reply is 22 Anthropic-style SSE events, each sent as its own chunk. "Direct" is the same client hitting the mock without Kestrel. Medians of three runs:

**v0.4.x · 2026-12-22** · [v0.6.0 ↗](docs/releases/v0.6.0.md#local-verification)

| Scenario | p50 direct | p50 via Kestrel | p99 direct | p99 via Kestrel | Throughput direct | Throughput via Kestrel |
| --- | --- | --- | --- | --- | --- | --- |
| Non-streaming JSON | 35 µs | 87 µs (+51 µs) | 67 µs | 108 µs (+41 µs) | 39,300 req/s | 15,300 req/s |
| Streaming SSE | 201 µs | 285 µs (+82 µs) | 258 µs | 329 µs (+69 µs) | 23,000 req/s | 7,400 req/s |

Latency is 2,000 sequential requests after 200 warm-up requests, with default settings. Throughput is 32 concurrent connections for 5 s with `--duplicate-window-ms 0`, because the default duplicate tracker holds 4,096 distinct bodies per 2 s window and rejects with `duplicate_tracker_capacity` above about 2,000 new requests per second. Kestrel's resident memory was 3.6 MiB idle and 5.8 MiB after the load runs. Next to a model call that takes hundreds of milliseconds, the added 50 to 90 µs is negligible.

Reproduce:

```sh
cargo build --release --locked
cargo run --release --locked --example overhead -- target/release/kestrel
```

## Configuration

Settings come from command-line flags first, then `KESTREL_*` environment variables, then the config file (`$KESTREL_CONFIG`, default `~/.config/kestrel/kestrel.env`, one `KEY=VALUE` per line). Run `kestrel serve --help` for descriptions.

| CLI flag | Env var | Default |
| --- | --- | --- |
| `--listen` | `KESTREL_LISTEN` | `127.0.0.1:8787` |
| `--upstream` | `KESTREL_UPSTREAM` | required |
| `--max-request-bytes` | `KESTREL_MAX_REQUEST_BYTES` | 1,048,576 |
| `--max-task-requests` | `KESTREL_MAX_TASK_REQUESTS` | 32 |
| `--max-task-input-bytes` | `KESTREL_MAX_TASK_INPUT_BYTES` | 8,388,608 |
| `--duplicate-window-ms` | `KESTREL_DUPLICATE_WINDOW_MS` | 2,000 (0 disables) |
| `--max-identical-requests` | `KESTREL_MAX_IDENTICAL_REQUESTS` | 3 |
| `--max-attempts` | `KESTREL_MAX_ATTEMPTS` | 1 |
| `--retries` | `KESTREL_RETRIES` | 0 |
| `--shared-idempotency` | `KESTREL_SHARED_IDEMPOTENCY` | `false` |
| `--anthropic-api-key` | `KESTREL_ANTHROPIC_API_KEY` | unset (CLI/env only) |
| `--openai-api-key` | `KESTREL_OPENAI_API_KEY` | unset (CLI/env only) |

The full behavior reference, privacy boundary, and limitations are in [README.zh-CN.md](README.zh-CN.md).

## Behavior summary

- Forwarded responses carry `x-kestrel-estimate-bytes` and `x-kestrel-limit-bytes`, and task requests also carry `x-kestrel-task-requests` and `x-kestrel-task-input-bytes`.
- Rejections use `400` with `x-should-retry: false` (Claude Code, Codex, and OpenCode treat `429` as an upstream rate limit and retry or hide the reason) and these reasons: `request_bytes_exceeded`, `task_requests_exceeded`, `task_input_bytes_exceeded`, `duplicate_request`, and `duplicate_tracker_capacity`.
- Connection retries per target are capped by the smaller of `--max-attempts` and `1 + --retries`. The last HTTP error passes through. A final connection failure returns 502.
- The stderr JSON logs (`request`, `response_usage`) omit query strings, bodies, `Authorization`, `x-api-key`, raw task IDs, and model text.
- All state lives in process memory, with at most 4096 tasks and 4096 active duplicate digests, and it resets on restart.

## Tests

```sh
cargo test --offline --locked
```

The integration tests in `tests/gateway.rs` and `tests/clients.rs` use localhost mock upstreams. Once dependencies are available, they need no internet connection or model.

## Website

The static site lives in [`site/`](site/index.html): HTML with inline CSS and a local [language bundle](site/languages.js), without third-party scripts or fonts. The [Pages workflow](.github/workflows/pages.yml) publishes it with the logo, favicon, hero, demo, desktop screenshots and [`assets/social-preview.png`](assets/social-preview.png).

[Image 2.5](assets) · `icon.png` · `hero-light.webp` · `hero-dark.webp` · `social-preview.png` · `desktop-demo.gif`

## License

[MIT](LICENSE)
