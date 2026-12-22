<div align="center">

<img src="assets/logo-mark.svg" width="96" alt="Magpie-Rust" />

# Magpie-Rust

### One Binary → Two Protocols → Zero Runaway Bills.

**Stop letting a looping Claude Code, Codex or OpenCode session drain your API bill.**<br/>
Magpie, stripped to the bone and forged in pure Rust: one 3.90 MiB binary that blocks loops locally in microseconds, bridges OpenAI ↔ Anthropic both ways, wires and restores your clients with one command, and stops dead when you tap your phone.

[![GitHub Stars](https://img.shields.io/github/stars/wnzai/magpie-rust?style=for-the-badge&logo=github&color=E23D2B&labelColor=14110E)](https://github.com/wnzai/magpie-rust/stargazers) [![Release](https://img.shields.io/github/v/release/wnzai/magpie-rust?style=for-the-badge&color=F4EFE6&labelColor=14110E)](https://github.com/wnzai/magpie-rust/releases/tag/v0.6.0) [![CI](https://img.shields.io/github/actions/workflow/status/wnzai/magpie-rust/ci.yml?branch=main&style=for-the-badge&label=CI&labelColor=14110E)](https://github.com/wnzai/magpie-rust/actions/workflows/ci.yml) [![Pure Rust](https://img.shields.io/badge/pure-Rust-E23D2B?style=for-the-badge&logo=rust&labelColor=14110E)](Cargo.toml) [![License MIT](https://img.shields.io/badge/license-MIT-F4EFE6?style=for-the-badge&labelColor=14110E)](LICENSE)

**[🌐 Website](https://wnzai.github.io/magpie-rust/?lang=en)** · **[🕹️ Live console](https://wnzai.github.io/magpie-rust/?lang=en#live-demo)** · **[⬇️ macOS](https://github.com/wnzai/magpie-rust/releases/download/v0.6.0/kestrel-desktop-macos-arm64.dmg)** · **[⬇️ Windows](https://github.com/wnzai/magpie-rust/releases/download/v0.6.0/kestrel-desktop-windows-x64.msi)** · **[⬇️ Linux](https://github.com/wnzai/magpie-rust/releases/download/v0.6.0/kestrel-desktop-linux-x64.AppImage)** · **[⬇️ Android](https://github.com/wnzai/magpie-rust/releases/download/v0.6.0/kestrel-android-v0.6.0-vc9-release.apk)** · [Release notes](docs/releases/v0.6.0.md)

**English** · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [Français](README.fr.md)

```sh
curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.6.0/scripts/install.sh | sh -s -- v0.6.0
```

<a href="https://wnzai.github.io/magpie-rust/?lang=en#live-demo">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/demo-dark.gif" />
  <img src="docs/screenshots/demo-light.gif" width="960" alt="Magpie-Rust interactive web console and phone breaker demo (simulated): active wiring, local 400 loop blocking, OpenAI ↔ Anthropic bridge, and instant phone PAUSE (HTTP 503)." />
</picture>
</a>

<sub>Simulated demo of the interactive website console and phone circuit breaker (zero local connection, no paid calls) — <a href="https://wnzai.github.io/magpie-rust/?lang=en#live-demo">click to try it live in your browser ↗</a>.</sub>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/showcase-dark.svg" />
  <img src="assets/showcase-light.svg" alt="Architecture: agents → Magpie-Rust on 127.0.0.1:8787 → upstream, with a phone breaker on the side." width="960" />
</picture>

</div>

### Why it hits different

| 😵 Direct calls / heavy proxies | 🛡️ Magpie-Rust one-click guard | 🦀 Pure Rust single binary |
| :--- | :--- | :--- |
| A looping agent bills you until someone notices | **Per-task request & byte budgets, duplicate-window loop blocking (`HTTP 400`) before the upstream sees it** | `3.90 MiB` binary · `3.8 MiB` idle RAM · `+61 µs` JSON / `+91 µs` SSE p50 |
| Each client is locked to its native API | **OpenAI ↔ Anthropic bridges (`/bridge/v1/*`), fail-closed, isolated keys, idempotency-gated `503` failover** | Forwards upstream model IDs and `/v1/models` unchanged: no catalog to drift |
| Three configs edited by hand; heavy stacks to run | **`kestrel connect` wires Claude Code, Codex and OpenCode; tray + phone breaker pause new requests (`HTTP 503`)** | Lossless `.kestrel.bak` backups, byte-exact `kestrel disconnect`, zero telemetry |

### Install in one line

```sh
curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.6.0/scripts/install.sh | sh -s -- v0.6.0
kestrel init --upstream https://api.anthropic.com && kestrel up
kestrel connect all && kestrel doctor      # undo: kestrel disconnect all && kestrel down
```

macOS arm64 / Linux x86_64. The script verifies the `.sha256` before installing to `~/.local/bin`. Windows: grab the `.zip` from Releases.

### 🤖 Or let your AI agent do it

> Install Magpie-Rust from github.com/wnzai/magpie-rust, verify the release checksum, ask me for my upstream and client, run `kestrel init` and `kestrel up`, connect the closed client, then check `/healthz` and `kestrel doctor` without making a paid request.

### Downloads (v0.6.0)

| macOS | Windows | Linux | Android breaker |
| :---: | :---: | :---: | :---: |
| [`.dmg` arm64](https://github.com/wnzai/magpie-rust/releases/download/v0.6.0/kestrel-desktop-macos-arm64.dmg) | [`.msi`](https://github.com/wnzai/magpie-rust/releases/download/v0.6.0/kestrel-desktop-windows-x64.msi) · [`.exe`](https://github.com/wnzai/magpie-rust/releases/download/v0.6.0/kestrel-desktop-windows-x64.exe) | [`.AppImage`](https://github.com/wnzai/magpie-rust/releases/download/v0.6.0/kestrel-desktop-linux-x64.AppImage) · [`.deb`](https://github.com/wnzai/magpie-rust/releases/download/v0.6.0/kestrel-desktop-linux-x64.deb) | [`.apk`](https://github.com/wnzai/magpie-rust/releases/download/v0.6.0/kestrel-android-v0.6.0-vc9-release.apk) |
| [CLI `.tar.gz`](https://github.com/wnzai/magpie-rust/releases/download/v0.6.0/macos-arm64.tar.gz) | [CLI `.zip`](https://github.com/wnzai/magpie-rust/releases/download/v0.6.0/windows-x86_64.zip) | [CLI `.tar.gz`](https://github.com/wnzai/magpie-rust/releases/download/v0.6.0/linux-x86_64.tar.gz) | [`SHA256SUMS.txt`](https://github.com/wnzai/magpie-rust/releases/download/v0.6.0/SHA256SUMS.txt) |

> [!NOTE]
> **Honest fine print:** the website console and the screenshots above use simulated or mock data and never touch your machine. Overhead numbers are the v0.5.0 local mock baseline. The CLI binary, config directory and backup suffix keep the `kestrel` name for compatibility.

## Why a smaller scope than [Magpie](https://github.com/yetone/magpie)?

Magpie-Rust forwards model names and /v1/models unchanged. It maintains no catalog that could drift, plugin marketplace, MCP Hub or automatic classifier. One API is enough by default. Override routes by protocol only when needed.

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
- **Cross-protocol 503 failover:** On `503` (or other pre-stream retryable failures), Magpie-Rust can fail over `/v1/chat/completions` → Anthropic `/v1/messages`, `/v1/messages` → OpenAI `/v1/chat/completions`, and stateless `/v1/responses` → Anthropic `/v1/messages` **only when** all of the following hold: an alternate upstream URL is configured, its independent API key (`--anthropic-api-key` / `--openai-api-key`) is configured, `--shared-idempotency` is enabled, the request includes a non-empty `Idempotency-Key`, and the request is statelessly translatable. Stateful or non-equivalent `/v1/responses` requests never silently fail over and return the upstream `503`.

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

> Magpie-Rust measures **request-body bytes**, plus model tokens when the upstream reports them. These are usage estimates for guardrails. They are not a bill or a cost figure.

By default Magpie-Rust listens on loopback only and never logs full prompts or request bodies.



## Quick start

Magpie-Rust sits between your coding agent and one upstream API. Three steps get it running.

### 1. Install

On Linux x86_64 or macOS arm64, this downloads the latest [GitHub Release](https://github.com/wnzai/magpie-rust/releases), checks its `.sha256`, and installs to `~/.local/bin`:

```sh
curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh
kestrel --version
```

If the installer says `~/.local/bin` is not on your `PATH`, run the `export PATH=...` line it prints. To pin a version, pass the tag: `... | sh -s -- v0.6.0`. Windows: download the `.zip` from the release and follow [deployment](docs/deployment.md#install-a-github-release). From source: `cargo install --locked --git https://github.com/wnzai/magpie-rust`.

### 2. Configure and start

```sh
kestrel init --upstream https://api.anthropic.com   # or https://api.openai.com, or http://127.0.0.1:8080
kestrel serve
```

`kestrel init` writes `~/.config/kestrel/kestrel.env` plus a Codex profile and an OpenCode config next to it, and prints the next steps. Use the upstream's base URL **without** `/v1`: clients already send `/v1/...` paths. `kestrel serve` listens on `http://127.0.0.1:8787` and logs one JSON line per request to stderr. Check it with `curl http://127.0.0.1:8787/healthz`.

Use the default upstream for all clients, or choose protocol-specific endpoints as shown above. Separate instances are optional.

### 3. Point your agent at Magpie-Rust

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
name = "Magpie-Rust"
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
      "name": "Magpie-Rust",
      "options": { "baseURL": "http://127.0.0.1:8787/v1", "apiKey": "{env:OPENAI_API_KEY}" },
      "models": { "gpt-5.5": { "name": "gpt-5.5" } }
    }
  },
  "model": "kestrel/gpt-5.5"
}
```

Pass `kestrel init --model <name>` to write a different model into the Codex and OpenCode files. The model must be one your upstream serves.

These setups were checked against Claude Code 2.1.332, codex-cli 0.179.0, and opencode 1.19.6 on 2026-12-22, each running a streamed turn with a tool call through Magpie-Rust to a local mock. Their captured requests are replayed in [`tests/clients.rs`](tests/clients.rs).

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
git clone https://github.com/wnzai/magpie-rust.git && cd kestrel
KESTREL_UPSTREAM=https://api.anthropic.com docker compose up --build
curl --fail http://127.0.0.1:8787/healthz
```

See [deployment](docs/deployment.md) for release installation, containers, and health checks, [support matrix](docs/support-matrix.md) for platform coverage, and [architecture](docs/architecture.md) for the request path.

## Desktop app

Magpie-Rust Desktop (`app/`, Tauri 2) wraps the same `kestrel` binary. It starts and stops the gateway, writes the config the way `kestrel init` does, shows copyable setup commands for Claude Code, Codex and OpenCode, and edits budgets and the duplicate window. The dashboard polls the gateway's local `GET /kestrel/status` every second: per-task budget bars, upstream reachability, p50/p99 latency, and recent requests with blocked ones in red and their reason. It follows the system light/dark theme and language (eight languages, switchable in the header).

<table><tr>
<td width="78%"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dashboard-dark.png" />
  <img src="docs/screenshots/app-dashboard-light.png" alt="Magpie-Rust Desktop v0.6.0, real UI rendered with mock status data (not a live paid run): reversible client wiring, failover history, per-task budgets, and requests blocked locally." width="100%" />
</picture></td>
<td width="22%"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/phone-dark.png" />
  <img src="docs/screenshots/phone-light.png" alt="Phone breaker: pause new requests from your phone (mock.local)" width="100%" />
</picture></td>
</tr></table>

<sub>Magpie-Rust Desktop v0.6.0, real UI rendered with mock status data (not a live paid run): reversible client wiring, failover history, per-task budgets, and requests blocked locally.</sub>

[Magpie-Rust Desktop v0.6.0](https://github.com/wnzai/magpie-rust/releases/tag/v0.6.0) is available for macOS arm64 (`.dmg`), Windows x64 (`.msi` and setup `.exe`) and Linux x64 (`.AppImage` and `.deb`). The desktop installers are unsigned (macOS Gatekeeper and Windows SmartScreen may show warnings). The [Android Companion APK (`v0.6.0`, `versionCode=9`)](https://github.com/wnzai/magpie-rust/releases/download/v0.6.0/kestrel-android-v0.6.0-vc9-release.apk) is offline release-signed with a pinned certificate (see [`mobile/android/SIGNING.md`](mobile/android/SIGNING.md)). To build Desktop locally:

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

Every message below is what Magpie-Rust prints. Rejections reach the client as HTTP `400` (or `502` for upstream failures) with `x-should-retry: false`, so Claude Code, Codex, and OpenCode show the message and stop instead of retrying.

| You see | Cause | Fix |
| --- | --- | --- |
| `kestrel: no upstream configured. Run kestrel init --upstream <URL> ...` | No config file, `--upstream`, or `KESTREL_UPSTREAM` | Run `kestrel init --upstream <URL>` |
| `kestrel: 127.0.0.1:8787 is already in use, probably by another kestrel ...` | Port taken | Stop the other process or pass `--listen 127.0.0.1:<port>` (then update the client base URL) |
| `drop the trailing /v1: clients already send /v1/... paths` | `--upstream` ended in `/v1` | Use the base URL it suggests |
| stderr `upstream_unreachable` at start; client shows `502 Magpie-Rust: could not connect to the upstream ...` | Upstream down or wrong URL | Start the upstream or fix `--upstream`. Add `--retries 2 --max-attempts 3` to retry connection failures |
| `400 Magpie-Rust: request body is N bytes, over the per-request limit of 1048576 ...` | Long conversation exceeded `--max-request-bytes` (Claude Code's first turn is already about 90 KB) | Raise `--max-request-bytes` (up to 64 MiB), or compact the conversation |
| `400 Magpie-Rust: this task already used its 32 requests ...` / `... over its limit of ...` | Task budget used up | Start a new `X-Kestrel-Task-Id`, or raise `--max-task-requests` / `--max-task-input-bytes` |
| `400 Magpie-Rust: identical request #4 inside the duplicate window ...` | The client sent the same body 4 times in 2 s, usually a retry loop | Investigate the loop. Raise `--max-identical-requests`, or set `--duplicate-window-ms 0` to disable |
| `400 Magpie-Rust: X-Kestrel-Task-Id must be sent once, as 1-64 characters ...` | Bad task header | Fix the header value |

## Overhead

Measured on an Apple M5 (10 cores), macOS 26.5, historical v0.4.x release build, against an in-process mock upstream that replies instantly. Each request carries a 4 KiB body with `x-api-key`. The streaming reply is 22 Anthropic-style SSE events, each sent as its own chunk. "Direct" is the same client hitting the mock without Magpie-Rust. Medians of three runs:

**v0.4.x · 2026-12-22** · [v0.6.0 ↗](docs/releases/v0.6.0.md#local-verification)

| Scenario | p50 direct | p50 via Magpie-Rust | p99 direct | p99 via Magpie-Rust | Throughput direct | Throughput via Magpie-Rust |
| --- | --- | --- | --- | --- | --- | --- |
| Non-streaming JSON | 35 µs | 87 µs (+51 µs) | 67 µs | 108 µs (+41 µs) | 39,300 req/s | 15,300 req/s |
| Streaming SSE | 201 µs | 285 µs (+82 µs) | 258 µs | 329 µs (+69 µs) | 23,000 req/s | 7,400 req/s |

Latency is 2,000 sequential requests after 200 warm-up requests, with default settings. Throughput is 32 concurrent connections for 5 s with `--duplicate-window-ms 0`, because the default duplicate tracker holds 4,096 distinct bodies per 2 s window and rejects with `duplicate_tracker_capacity` above about 2,000 new requests per second. Magpie-Rust's resident memory was 3.6 MiB idle and 5.8 MiB after the load runs. Next to a model call that takes hundreds of milliseconds, the added 50 to 90 µs is negligible.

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

## FAQ

<details>
<summary><strong>Will <code>kestrel connect</code> break or overwrite my Claude Code, Codex, or OpenCode config? How do I restore it?</strong></summary>

No. Before editing any client config, `kestrel connect` writes a lossless `.kestrel.bak` backup alongside a `.kestrel.json` ownership marker (close clients first). Running `kestrel disconnect all` restores the exact original bytes—or deletes the file if Magpie-Rust created it from scratch. If you edited the file after connecting, Magpie-Rust warns you instead of clobbering your changes.

</details>

<details>
<summary><strong>Does OpenAI ↔ Anthropic bridging or 503 failover mix or leak my API keys?</strong></summary>

Never. Same-protocol routes pass your original `Authorization` or `x-api-key` straight to the matching upstream. Cross-protocol bridges (`/bridge/v1/*`) and cross-protocol `503` failover **never** forward one provider's credentials to another provider—they require an independent `--anthropic-api-key` (`KESTREL_ANTHROPIC_API_KEY`) or `--openai-api-key` (`KESTREL_OPENAI_API_KEY`) supplied via CLI/env only. Keys are never written to `kestrel.env`, `/kestrel/status`, or stderr logs.

</details>

<details>
<summary><strong>Does the phone circuit breaker need a cloud server or account?</strong></summary>

No. It runs strictly on your local LAN over HTTPS (`companion.py` on `:9443`) using a certificate trusted by your phone and a one-time QR code or link (24-hour `HttpOnly` session, zero provider keys on the phone). The gateway itself stays bound to `127.0.0.1:8787`, and the companion is read-only by default unless you explicitly enable `--control-dir`.

</details>

<details>
<summary><strong>Why keep a smaller scope than Magpie?</strong></summary>

Magpie-Rust focuses on being a `3.90 MiB` pure-Rust safety layer (`3.8 MiB` idle RAM, `+61 µs` JSON p50) that forwards upstream model IDs and `/v1/models` unchanged. It intentionally omits a drifting model catalog, plugin marketplace, MCP Hub, and automatic classifier so there is nothing extra to maintain or break.

</details>

<details>
<summary><strong>Why do local rejections return HTTP 400 instead of 429, and why is the CLI still named <code>kestrel</code>?</strong></summary>

Claude Code, Codex, and OpenCode treat `429` as a transient upstream rate limit and either retry in a loop or hide the reason. Returning `400` with `x-should-retry: false` stops the loop immediately and prints the exact flag to adjust. The CLI binary (`kestrel`), config directory (`~/.config/kestrel/`), and `.kestrel.bak` backup suffix keep their original name so existing scripts and backups remain compatible.

</details>

## Documentation

| Document | What it covers |
| --- | --- |
| [Release notes (`v0.6.0`)](docs/releases/v0.6.0.md) | Bidirectional bridges, Responses SSE checks, safe 503 failover, and release-signed Android APK |
| [Changelog](CHANGELOG.md) | Full version-by-version history |
| [Architecture](docs/architecture.md) | Request flow, guardrails, bridge boundaries, and pause gate |
| [Deployment guide](docs/deployment.md) | Prebuilt binaries, Docker Compose, health checks, and isolation flags |
| [Support matrix](docs/support-matrix.md) | Verified platforms, client versions, and feature coverage |
| [Android release signing](mobile/android/SIGNING.md) | Offline APK signing, pinned certificate fingerprint, and checksum verification |
| [Security policy](SECURITY.md) | Threat model, credential boundaries, and vulnerability reporting |
| [Contributing guide](CONTRIBUTING.md) | Development workflow, coding conventions, and PR checklist |

## Contributing & Community

Contributions are welcome—whether you want to add wiring adapters for more AI coding clients, strengthen cross-protocol translation and SSE edge-case tests, or improve documentation across the 8 languages.

Before opening a pull request, run the local checks:

```sh
cargo fmt --check && cargo test --locked
```

- Start a conversation or share your setup in [GitHub Discussions](https://github.com/wnzai/magpie-rust/discussions).
- Report bugs or request features via [GitHub Issues](https://github.com/wnzai/magpie-rust/issues).
- Read [`CONTRIBUTING.md`](CONTRIBUTING.md) for guidelines and test details.

## More Projects by [@wnzai](https://github.com/wnzai)

- **[UnRattle](https://github.com/wnzai/unrattle)** ([unrattle.online](https://unrattle.online/)) — Translate Anthropic Rattle (`.rt`) into idiomatic Rust Cargo projects in milliseconds (zero-install browser WASM + offline CLI).
- **[Curtain](https://github.com/wnzai/curtain)** — See and mask what computer-use agents see on your Mac screen (local audit and redaction layer for Skydive / Claude Computer Use).
- **[Parachute](https://github.com/wnzai/parachute)** — Automatically redact private text and screenshots locally before sending to AI, and scan web pages for hidden prompt injections.
- **[PortaPlug](https://github.com/wnzai/portaplug)** — Convert and run OpenAI/Codex plugins seamlessly in Claude Code, Cursor, and OpenCode.

## ⭐ Star History

<a href="https://www.star-history.com/?repos=wnzai%2Fmagpie-rust&type=date&legend=top-left">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=wnzai/magpie-rust&type=date&theme=dark&legend=top-left" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=wnzai/magpie-rust&type=date&legend=top-left" />
    <img alt="Star History Chart for wnzai/magpie-rust" src="https://api.star-history.com/chart?repos=wnzai/magpie-rust&type=date&legend=top-left" />
  </picture>
</a>

## License

[MIT](LICENSE)
