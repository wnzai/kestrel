<div align="center">

**English** · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Deutsch](README.de.md) · [Français](README.fr.md)

<a href="https://wnzai.github.io/magpie-rust/?lang=en">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/mark-dark.svg" />
  <img src="assets/brand/mark.svg" width="88" height="88" alt="Magpie-Rust" />
</picture>
</a>

<h1>Magpie-Rust</h1>

**The 6.7 MiB seatbelt for API-key coding agents.**

<a href="https://wnzai.github.io/magpie-rust/?lang=en">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
  <img src="assets/banner-light.svg" width="100%" alt="Magpie-Rust — The 6.7 MiB seatbelt for API-key coding agents: 17× smaller, 4.6 MiB RAM, +61 µs p50, 429 auto-failover, and phone kill-switch" />
</picture>
</a>

### **2 AM: Claude Code hits a `429` and freezes — or a looping agent burns through your API bill overnight.**

**Magpie-Rust is the `6.7 MiB` pure-Rust seatbelt for API-key coding agents** (**17× smaller**, `4.6 MiB` idle RAM, `+61 µs` p50). Run `magpie-rust setup` to wire Claude Code, Codex, OpenCode, or Gemini CLI with `429`, `usage` & `pace` routing, in-memory privacy redaction, USD cost tracking, zero `5xx` double-billing, and a phone kill-switch.

[![Stars](https://img.shields.io/github/stars/wnzai/magpie-rust?style=flat-square&color=2563EB&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust) [![Release](https://img.shields.io/github/v/release/wnzai/magpie-rust?style=flat-square&color=0B0B0E&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/releases/tag/v0.12.6) [![Downloads](https://img.shields.io/github/downloads/wnzai/magpie-rust/total?style=flat-square&color=0B0B0E&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/releases) [![Binary](https://img.shields.io/badge/binary-6.7%20MiB-2563EB?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.12.3.md) [![Idle RAM](https://img.shields.io/badge/idle%20RAM-4.6%20MiB-0B0B0E?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.5.0.md#local-verification) [![p50 Overhead](https://img.shields.io/badge/p50-+61%20%C2%B5s-10B981?style=flat-square&labelColor=F8FAFC)](docs/releases/v0.5.0.md#local-verification) [![License MIT](https://img.shields.io/badge/license-MIT-0B0B0E?style=flat-square&labelColor=F8FAFC)](LICENSE) [![CI](https://img.shields.io/github/actions/workflow/status/wnzai/magpie-rust/ci.yml?branch=main&style=flat-square&label=CI&color=2563EB&labelColor=F8FAFC)](https://github.com/wnzai/magpie-rust/actions/workflows/ci.yml)

**[🌐 Website](https://wnzai.github.io/magpie-rust/?lang=en)** · **[🕹️ Interactive Demo](https://wnzai.github.io/magpie-rust/?lang=en#live-demo)** · **[⬇️ macOS](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-desktop-macos-arm64.dmg)** · **[⬇️ Windows](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-desktop-windows-x64.msi)** · **[⬇️ Linux](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-desktop-linux-x64.AppImage)** · **[⬇️ Android](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-android-v0.12.6-vc40-release.apk)** · **[⭐ Star](https://github.com/wnzai/magpie-rust)**

**[Try without installing](https://wnzai.github.io/magpie-rust/#live-demo) · [First run & OS warnings](docs/first-run.md)**<br>
macOS builds are not notarized. Windows builds are unsigned. Managed devices may block them.

```sh
brew install wnzai/tap/magpie-rust
# or: curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.6/scripts/install.sh | sh -s -- v0.12.6
```

```sh
magpie-rust setup          # interactive wizard (provider, agent, up, smoke test)
magpie-rust import-magpie  # one-click migrate providers, key pools & quotaGroups
magpie-rust privacy on     # optional in-memory secret redaction
magpie-rust quota          # tokens, USD cost, live upstream quotaGroups & failovers
```

<a href="https://wnzai.github.io/magpie-rust/?lang=en#live-demo">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/demo-dark.gif" />
  <img src="docs/screenshots/demo-light.gif" width="900" alt="Magpie-Rust interactive stage (simulated): agents bound to provider/model, group failover on 429, profile switch, quota bars, loop blocking and the phone PAUSE button." />
</picture>
</a>

<sub>Simulated demo of the website stage (no local connection, no paid calls) — <a href="https://wnzai.github.io/magpie-rust/?lang=en#live-demo">try Simulate 429 &amp; Phone PAUSE live in your browser ↗</a></sub>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/showcase-dark.svg" />
  <img src="assets/showcase-light.svg" alt="Agents → magpie-rust on 127.0.0.1:8787 → provider pool with group failover on 429, OpenAI ↔ Anthropic bridge and a phone kill-switch." width="960" />
</picture>

</div>

### Why choose Magpie-Rust

| Dimension | 🦀 **Magpie-Rust (`v0.12.3`)** | 🐦 **[Magpie](https://github.com/yetone/magpie) (`v0.1.7254`)** | 😵 **Direct / Unmanaged Keys** |
| :--- | :--- | :--- | :--- |
| **Subscription sign-in (ChatGPT Pro / Claude Max)** | `auth import` + Subscription passthrough (same agent keeps its own subscription + seatbelt + optional `429` API-key fallback) | ✅ Cross-agent subscription sharing | ❌ |
| **CLI binary (macOS arm64)** | **`6.7 MiB`** pure Rust (**17× smaller**) | `111.1 MiB` Go binary | — |
| **Desktop installer (macOS)** | **`6.1 MiB`** Tauri 2 DMG (**7.4× smaller**) | `44.5 MiB` DMG | — |
| **Idle / post-load RAM** | **`4.6 MiB`** idle · **`5.6 MiB`** post-load | Go runtime + GUI shell | — |
| **Added p50 latency** | **`+61 µs`** JSON · **`+91 µs`** SSE (Apple M5) | Local Go proxy hop | `0 µs` |
| **Magpie-style CLI commands** | ✅ `claude`/`codex`/`opencode`/`gemini`, `group`, `save`/`use`, `quota` | ✅ Native | ❌ Hand-edit configs |
| **Real Claude Code & Codex 0.179.0** | ✅ Verified in [`tests/clients.rs`](tests/clients.rs) | ✅ Native | Native API only |
| **`429` failover & cross-protocol bridge** | ✅ Auto-hop + fail-closed OpenAI ↔ Anthropic bridge | ✅ Built-in | ❌ Agent stalls on `429` |
| **`5xx` anti-double-billing** | ✅ Default-safe (opt-in `Idempotency-Key` / `--failover-on-5xx`) | Standard retry | ❌ Client-dependent |
| **Per-task anti-loop budgets** | ✅ Local `HTTP 400` + duplicate-window block (`X-Magpie-Task-Id`) | ❌ Not built-in | ❌ Silent runaway bill |
| **Phone one-tap kill-switch** | ✅ LAN HTTPS PWA + `~80 KiB` signed Android APK → `HTTP 503` | ❌ Not built-in | ❌ No remote cutoff |
| **Byte-exact config restore** | ✅ Lossless `.magpie-rust.bak` | Config rewrite | ❌ Manual backups |
| **In-memory privacy redaction** | ✅ `magpie-rust privacy on` (stable placeholders, JSON/SSE/cross-protocol, RAM-only) | ✅ Built-in | ❌ Raw secrets sent |
| **Cost tracking** | ✅ Built-in pricing table + `price set` overrides, `quota` USD cost | ✅ Built-in | ❌ Check dashboards |
| **`usage` least-used routing** | ✅ `failover` / `round-robin` / `usage` | ✅ Built-in | ❌ Manual switching |
| **LAN sharing + per-caller quotas** | ✅ `magpie-rust share on` + `key add` (SHA-256 keys, daily tokens / monthly USD → `429`, `/api/status` gated) | ✅ Built-in | ❌ Share raw provider keys |
| **`pace` routing** | ✅ `routing=pace` (`remaining_quota / time_to_reset` via `--quota-limit` & `--quota-reset`) | ✅ Built-in | ❌ Manual switching |
| **Who it's for** | API-key, coding-plan (GLM / Kimi / DeepSeek), local-model, & passthrough-seatbelt users who want protection against `429` stalls & runaway bills | Users who want to share ChatGPT Pro / Claude Max / Copilot subscriptions across agents | Single key, low-volume manual runs |

<sub>**Reproducible sources:** binary & installer sizes from `gh release view v0.12.3` and `gh api repos/yetone/magpie/releases/latest` (`v0.1.7254`); latency & RSS from the `v0.5.0` local mock baseline on Apple M5 (`cargo run --release --locked --example overhead -- target/release/magpie-rust`).</sub>

> **Scope & passthrough:** Built for API keys, key-based coding plans (GLM, Kimi, DeepSeek, etc.), and local models — plus **same-agent subscription passthrough** (`magpie-rust claude passthrough`) so your own Claude / Codex subscription gets anti-loop budgets, a phone kill-switch, and optional `429` API-key fallback.
>
> Import credentials from a signed-in CLI with `magpie-rust auth import codex` (also `claude` or `gemini`). Import stores tokens in `~/.config/magpie-rust/magpie.json` (mode 0600 on Unix). Check with `magpie-rust auth status`. For Codex, try `magpie-rust codex codex-oauth/gpt-5.6-luna` or choose a model available to your account. For a custom Codex provider, launch with `codex --profile magpie-rust`. Existing managed inline profiles require `magpie-rust disconnect codex` before rebinding.

### Install in one line

```sh
brew install wnzai/tap/magpie-rust
# or via curl (macOS arm64 / Linux x86_64):
curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh

# or migrate existing original Magpie providers, multi-key pools & quotaGroups in one command:
magpie-rust import-magpie --dry-run && magpie-rust import-magpie

# add accounts (keys stay in env vars)
magpie-rust provider add anthropic --api-key-env ANTHROPIC_API_KEY
magpie-rust provider add openai --api-key-env OPENAI_API_KEY
magpie-rust provider add deepseek --api-key-env DEEPSEEK_API_KEY
# one failover group across plans
magpie-rust group add opus-pool models=anthropic/claude-opus-5-5,openai/gpt-5.5,deepseek/deepseek-v4 routing=failover
# bind agents, then save the scene
magpie-rust claude group/opus-pool
magpie-rust codex deepseek/deepseek-v4
magpie-rust save work && magpie-rust use work
# start, check, read the ledger
magpie-rust up && magpie-rust doctor && magpie-rust quota
```

macOS arm64 / Linux x86_64. The script verifies the `.sha256` and installs `magpie-rust` to `~/.local/bin`. Windows: grab the `.zip` from Releases.

### 🤖 Or let your AI agent do it

> Install magpie-rust from github.com/wnzai/magpie-rust (via `brew install wnzai/tap/magpie-rust` or the verified release installer), add my providers with `magpie-rust provider add`, create a failover group, bind my agent with `magpie-rust claude group/<name>`, run `magpie-rust up` and `magpie-rust doctor`, then show `magpie-rust quota` without making a paid request.

### Downloads (v0.12.6)

| macOS | Windows | Linux | Android breaker |
| :---: | :---: | :---: | :---: |
| [`.dmg` arm64](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-desktop-macos-arm64.dmg) | [`.msi`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-desktop-windows-x64.msi) · [`.exe`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-desktop-windows-x64.exe) | [`.AppImage`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-desktop-linux-x64.AppImage) · [`.deb`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-desktop-linux-x64.deb) | [`.apk`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-android-v0.12.6-vc40-release.apk) |
| [CLI `.tar.gz`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-macos-arm64.tar.gz) | [CLI `.zip`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-windows-x86_64.zip) | [CLI `.tar.gz`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-linux-x86_64.tar.gz) | [`SHA256SUMS.txt`](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/SHA256SUMS.txt) |

> [!TIP]
> **macOS Desktop** · The installer verifies SHA-256 and keeps your configuration.
> ```sh
> curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.12.6/scripts/install.sh | sh -s -- --desktop v0.12.6
> ```
> [First run & OS warnings](docs/first-run.md) · macOS (ad hoc) / Windows (unsigned)

> [!TIP]
> **Updates & upgrades (all platforms):** run `magpie-rust update` (CLI), open **Settings → Updates** (Desktop), or tap **Check for updates** (Android Companion). Stable releases only, 24 h rate-limited, 3 s timeout, offline non-blocking, zero user data sent, no silent installation, and existing config is always preserved. Disable auto-checks anytime via `magpie-rust update --auto off`, `MAGPIE_RUST_NO_UPDATE_CHECK=1`, or the GUI toggle. Upgrading from `v0.9.2` or earlier? See [deployment.md](docs/deployment.md#upgrading-from-v092-or-earlier-first-time-upgrade).

> [!NOTE]
> **Honest fine print:** the website stage, GIFs and screenshots use simulated or mock data and never touch your machine. Overhead numbers are the v0.5.0 local mock baseline. Existing pre-v0.8.0 installations are migrated automatically on first run.

## Privacy, LAN sharing & `pace` routing

### In-memory privacy redaction

```sh
magpie-rust privacy on
```

Before forwarding, Magpie-Rust replaces API keys, private keys, bearer tokens, emails, and Luhn/checksum-valid card or ID numbers with stable placeholders (`{{API_KEY_xxxx}}`, keeping prompt caches warm) and restores originals in JSON, SSE, and cross-protocol tool-call responses. Originals stay strictly in process memory — never written to disk — and `magpie-rust quota` / `status` report the session redaction count.

### LAN sharing & per-caller quotas

```sh
magpie-rust share on --listen 0.0.0.0:8787
magpie-rust key add teammate --daily-tokens 200000 --monthly-usd 20 --models group/opus-pool
magpie-rust key list && magpie-rust quota
```

- **Default off:** Magpie-Rust stays bound to `127.0.0.1:8787` until you run `share on` (which prints your LAN URL).
- **Caller keys & quotas:** `key add` prints the generated `mgp_...` key once and stores only its SHA-256 hash on disk. Incoming keys are verified with constant-time hash comparison and never logged. Missing or invalid keys from LAN return `401` (loopback `127.0.0.1` is exempt unless `--require-key-local` is set); exceeding a daily token or monthly USD cap returns `429` with `limit_name`, `reset_at`, and `Retry-After`. `magpie-rust quota` (and `--json`) adds a **By Caller** summary.
- **Status & mobile breaker auth:** When LAN sharing is enabled, `GET /api/status` also requires a valid caller key for non-loopback requests (and locally if `--require-key-local` is enabled) and never exposes key hashes or secrets. The phone kill-switch continues to use its dedicated LAN HTTPS pairing mechanism (`companion.py` on `:9443`, one-time QR/link → 24-hour `HttpOnly` session, zero provider keys on the phone).

### `pace` vs `usage` routing

- **`usage`** (`routing=usage`) picks the enabled target with the **lowest cumulative token usage** in the ledger — ideal when accounts have identical limits or no reset window.
- **`pace`** (`routing=pace`) picks the enabled target with the **highest remaining quota per second until reset** (`remaining_quota / seconds_until_reset`), computed from each provider's `--quota-limit <tokens>` and `--quota-reset daily|weekly|monthly` plus windowed usage in the ledger. Accounts with more unused quota or an imminent reset are burned first so quota does not go to waste before reset:

```sh
magpie-rust provider add plan-a --api-key-env PLAN_A_KEY --quota-limit 500000 --quota-reset daily
magpie-rust provider add plan-b --api-key-env PLAN_B_KEY --quota-limit 2000000 --quota-reset monthly
magpie-rust group add paced-pool models=plan-a/claude-opus-5-5,plan-b/claude-opus-5-5 routing=pace
```

## Why a smaller scope than [Magpie](https://github.com/yetone/magpie)?

Magpie-Rust forwards model names and /v1/models unchanged. It maintains no catalog that could drift, plugin marketplace, MCP Hub or automatic classifier. One API is enough by default. Override routes by protocol only when needed.

Desktop and the CLI use the same endpoint overrides. Close clients first. Connect backs up each file to `.magpie-rust.bak` and writes a `.magpie-rust.json` marker (both restricted to owner-only permissions) while preserving existing config file permissions. Disconnect restores original bytes and file permissions, or removes a newly created file. If a file changed, reconcile edits manually. `magpie-rust doctor` prints a human-readable checklist (pass `--json` for raw JSON) covering the port, TCP latency and client wiring. Use `--home DIR` (or `MAGPIE_RUST_HOME`) for an isolated setup.

```sh
magpie-rust init --upstream http://127.0.0.1:8080
magpie-rust connect all
magpie-rust doctor
magpie-rust serve --anthropic-upstream http://127.0.0.1:8081 --openai-upstream http://127.0.0.1:8082 --fallback http://127.0.0.1:8083,http://127.0.0.1:8084
```

`magpie-rust connect <claude|codex|opencode|all>` · `magpie-rust disconnect <claude|codex|opencode|all>` · `magpie-rust doctor --home DIR`

| CLI | Environment variable | API |
| --- | --- | --- |
| `--home` | `MAGPIE_RUST_HOME` | Isolate gateway & client config root |
| `--anthropic-upstream` | `MAGPIE_RUST_ANTHROPIC_UPSTREAM` | /v1/messages |
| `--openai-upstream` | `MAGPIE_RUST_OPENAI_UPSTREAM` | /v1/responses · /v1/responses/* · /v1/chat/completions · /v1/models |
| `--fallback` | `MAGPIE_RUST_FALLBACK_UPSTREAMS` | URL,URL |
| `--anthropic-api-key` | `MAGPIE_RUST_ANTHROPIC_API_KEY` | Independent key used only when forwarding to Anthropic (CLI/env only, never written to config) |
| `--openai-api-key` | `MAGPIE_RUST_OPENAI_API_KEY` | Independent key used only when forwarding to OpenAI (CLI/env only, never written to config) |
| `--shared-idempotency` | `MAGPIE_RUST_SHARED_IDEMPOTENCY` | Opt-in flag allowing POST 5xx/timeout failover when the request carries a non-empty `Idempotency-Key` |
| `--failover-on-5xx` | `MAGPIE_RUST_FAILOVER_ON_5XX` | Explicit opt-in allowing unkeyed group POST failover on ambiguous `5xx`/timeout responses (accepts potential double-billing) |

Routing groups (`group/<name>`) match on URL path only (preserving query strings such as Claude Code's `/v1/messages?beta=true` on same-protocol routes) and switch automatically by default **only** on guaranteed-unprocessed failures: TCP connection errors, HTTP `429`, and explicit `402`/`422` quota exhaustion. Ambiguous `500`/`502`/`503`/`504` responses and read timeouts on `POST` never replay by default (the gateway returns the upstream `5xx` with `x-magpie-failover-skipped` and logs `failover_blocked`); enable safe keyed replay with `--shared-idempotency` + `Idempotency-Key`, or explicitly opt in with `--failover-on-5xx`. Never fails over after streaming starts or on an empty HTTP 200. **Only configure trusted destinations. Same-protocol targets receive the original body and Authorization or x-api-key; cross-protocol bridges and failover never forward one provider's credentials to another provider. No telemetry.**

### Cross-protocol bridges & safe failover

Same-protocol paths (`/v1/messages`, `/v1/chat/completions`, `/v1/responses`, `/v1/responses/*`) pass through unchanged (including query strings) to their matching upstream, preserving all provider-native parameters (such as `previous_response_id`, `store`, `reasoning`, and server-side tools).

When you need protocol translation or cross-protocol failover:

- **Cross-protocol bridges (JSON & SSE, verified on real Claude Code & Codex CLI 0.179.0 payloads):**
  - `POST /bridge/v1/messages` (and group failover `/v1/messages` → OpenAI Chat or OpenAI Responses): supports string and content-block array `system`, Anthropic `image` (base64/URL) ↔ `image_url`/`input_image`, `document` (PDF base64/URL) ↔ `file`/`input_file`, `web_search_20250305` ↔ `web_search_options`/`web_search_preview`, `thinking` / `output_config.effort` ↔ `reasoning_effort` / `reasoning` (and reverse Chat `reasoning_content` / Responses `reasoning` summary → Anthropic `thinking` blocks in JSON & SSE), plus parallel `tool_use` and string/array `tool_result` blocks.
  - `POST /bridge/v1/chat/completions` (and group failover `/v1/chat/completions` → Anthropic): text, `image_url` (base64/URL), PDF `file`, `web_search_options`/`web_search_preview` → `web_search_20250305`, `strict: true` function schemas and `response_format` (`json_schema`/`json_object`) degraded into Anthropic `input_schema` + system constraints, parallel tool calls, merged `tool_result` turns, and `reasoning_effort` ↔ `thinking` / `reasoning_content`.
  - `POST /bridge/v1/responses` (and group failover `/v1/responses` → Anthropic): text, `input_image`, PDF `input_file`, `instructions`/leading `developer`/`system`, `function` tools (including `strict: true`), `text.format` (`json_schema`/`json_object`), `web_search`/`web_search_preview` → `web_search_20250305`, parallel `function_call`/`function_call_output`, `reasoning.effort` ↔ Anthropic `thinking` → Responses `reasoning` summary items (JSON & SSE), local gateway session chaining (`previous_response_id`, `store: true`, `conversation` with TTL, LRU cap, and optional `--persist-sessions`), plus full Responses SSE lifecycle (`response.created` → `response.completed`/`response.incomplete`).
- **Explicit fail-closed rejections (never silently swallowed):** `/bridge/v1/responses/*` sub-resources (retrieve/delete/cancel/input_items), `background: true`, `item_reference`, unknown/expired `previous_response_id`, non-equivalent server tools (`file_search`, `code_interpreter`, `computer_use_preview`, `image_generation`, `mcp`, Anthropic `computer_*`/`bash_*`), audio blocks (`audio`/`input_audio`), server-side `file_id` references without inline data/URL, and unknown `include` options fail closed with `400` (`x-should-retry: false`). When a group backup target is skipped, Magpie-Rust logs `candidate_skipped` and returns `x-magpie-skipped-targets` / `x-magpie-failover-skipped` headers explaining which backup was skipped and why.
- **Credential isolation:** `/bridge/v1/chat/completions` and `/bridge/v1/responses` never forward OpenAI `Authorization: Bearer` headers to Anthropic; they require `--anthropic-api-key` (`MAGPIE_RUST_ANTHROPIC_API_KEY`) or an explicit `x-api-key` header (otherwise `401`). API keys are never written to `magpie-rust.env`, `/api/status`, or stderr logs.
- **5xx failover protection:** On ambiguous `5xx` (such as `503`), POST failover activates only with `--shared-idempotency` + a non-empty `Idempotency-Key` (or explicit `--failover-on-5xx` for groups). Stateful or non-equivalent requests never silently fail over and report skipped targets via response headers and stderr logs.

```sh
# Example: OpenAI primary with safe cross-protocol failover to Anthropic
MAGPIE_RUST_ANTHROPIC_API_KEY="$ANTHROPIC_API_KEY" \
magpie-rust serve \
  --upstream https://api.openai.com \
  --openai-upstream https://api.openai.com \
  --anthropic-upstream https://api.anthropic.com \
  --shared-idempotency
```

`GET /api/status` → `upstreams`, `current_upstream`, `failover_count`, `failovers` · [CLI / Desktop](docs/architecture.md) · [v0.12.6 release notes](docs/releases/v0.12.6.md)


- **Local only by default.** It binds to `127.0.0.1:8787`, runs as a single binary, and needs no GUI. It never starts a model.
- **Budget guardrails.** It sets per-request and per-task caps on request-body bytes and request count, and over-budget requests get a `400` whose `error.message` says which flag to change, plus `reason`, `estimate`, and `limit`.
- **Duplicate blocking.** Identical requests that repeat inside a time window are rejected before they reach the upstream.
- **Stream protection.** SSE events are forwarded in their original byte order. Empty `tool_calls` completions on Chat, Responses API SSE lifecycle violations or EOF truncation before a terminal event (`response.completed`/`incomplete`/`failed`/`cancelled`), malformed bridged tool JSON, and upstream disconnects end the stream with an error and `complete: false` instead of a silent success.

> Magpie-Rust measures **request-body bytes**, plus model tokens when the upstream reports them. These are usage estimates for guardrails. They are not a bill or a cost figure.

By default Magpie-Rust listens on loopback only and never logs full prompts or request bodies.



## Quick start

Magpie-Rust sits between your coding agent and one upstream API. Three steps get it running.

### 1. Install

On macOS arm64 or Linux x86_64, install via Homebrew or download the latest [GitHub Release](https://github.com/wnzai/magpie-rust/releases) with `.sha256` verification:

```sh
brew install wnzai/tap/magpie-rust
# or:
curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh
magpie-rust --version
```

If the script says `~/.local/bin` is not on your `PATH`, run the `export PATH=...` line it prints. To pin a version, pass the tag: `... | sh -s -- v0.12.6`. Windows: download the `.zip` from the release and follow [deployment](docs/deployment.md#install-a-github-release). From source: `cargo install --locked --git https://github.com/wnzai/magpie-rust`.

### 2. Configure and start

#### Free-to-start routes (zero paid key required)

```sh
# Local models via Ollama (100% offline, no key)
magpie-rust provider add ollama --models qwen3-coder

# Gemini API free-tier key
magpie-rust provider add gemini --api-key-env GEMINI_API_KEY --models gemini-2.5-flash

# OpenRouter free models
magpie-rust provider add openrouter --api-key-env OPENROUTER_API_KEY --models deepseek/deepseek-r1:free
```

#### Same-agent subscription passthrough (keep your own subscription + add the seatbelt)

In passthrough mode, wrap your already-logged-in Claude Code or Codex without importing OAuth tokens (client `Authorization` / `x-api-key` headers pass straight to the official same-protocol endpoint, never written to disk or logged):

```sh
# 1. One-command passthrough seatbelt (anti-loop budgets, duplicate block, phone pause, quota)
magpie-rust claude passthrough && magpie-rust up

# 2. Or fail over from your subscription to an API key automatically on 429:
magpie-rust provider add claude-sub --protocol anthropic --base-url https://api.anthropic.com --auth passthrough
magpie-rust provider add deepseek --api-key-env DEEPSEEK_API_KEY
magpie-rust group add sub-fallback models=claude-sub/*,deepseek/deepseek-chat routing=failover
magpie-rust claude group/sub-fallback && magpie-rust up
```

#### Legacy single-upstream mode

```sh
magpie-rust init --upstream https://api.anthropic.com   # or https://api.openai.com, or http://127.0.0.1:8080
magpie-rust serve
```

`magpie-rust init` writes `~/.config/magpie-rust/magpie-rust.env` plus a Codex profile and an OpenCode config next to it, and prints the next steps. Use the upstream's base URL **without** `/v1`: clients already send `/v1/...` paths. `magpie-rust serve` listens on `http://127.0.0.1:8787` and logs one JSON line per request to stderr. Check it with `curl http://127.0.0.1:8787/healthz`.

Use the default upstream for all clients, or choose protocol-specific endpoints as shown above. Separate instances are optional.

### 3. Point your agent at Magpie-Rust

Only configure trusted destinations. Each attempted server receives the original body and Authorization or x-api-key. No telemetry.

**Claude Code** (Anthropic Messages API, `x-api-key`):

```sh
export ANTHROPIC_BASE_URL=http://127.0.0.1:8787
export ANTHROPIC_API_KEY=sk-ant-...        # sent as x-api-key
claude
```

**Codex** (OpenAI Responses API, `Authorization: Bearer`). `magpie-rust init` wrote the profile, so copy it into Codex's config directory:

```sh
cp ~/.config/magpie-rust/codex.config.toml "${CODEX_HOME:-$HOME/.codex}/magpie-rust.config.toml"
export OPENAI_API_KEY=sk-...
codex --profile magpie-rust
```

The profile contains:

```toml
model = "gpt-5.5"
model_provider = "magpie-rust"

[model_providers.magpie-rust]
name = "Magpie-Rust"
base_url = "http://127.0.0.1:8787/v1"
env_key = "OPENAI_API_KEY"
wire_api = "responses"
```

**OpenCode** (OpenAI Chat Completions, `Authorization: Bearer`):

```sh
export OPENAI_API_KEY=sk-...
OPENCODE_CONFIG=~/.config/magpie-rust/opencode.json opencode
```

Or merge its `provider.magpie-rust` block into your project's `opencode.json`:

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

Pass `magpie-rust init --model <name>` to write a different model into the Codex and OpenCode files. The model must be one your upstream serves.

These setups were checked against Claude Code 2.1.332, codex-cli 0.179.0, and opencode 1.19.6, each running a streamed turn with a tool call through Magpie-Rust to a local mock. Their captured requests are replayed in [`tests/clients.rs`](tests/clients.rs).

### Per-task budgets

Budgets on request count and total bytes apply per `X-Magpie-Task-Id` header (1-64 characters of `A-Za-z0-9._-`). Each client can send one:

| Client | How to add the header |
| --- | --- |
| Claude Code | `export ANTHROPIC_CUSTOM_HEADERS='X-Magpie-Task-Id: refactor-42'` |
| Codex | in the profile's `[model_providers.magpie-rust]`: `http_headers = { "X-Magpie-Task-Id" = "refactor-42" }` |
| OpenCode | in `provider.magpie-rust.options`: `"headers": { "X-Magpie-Task-Id": "refactor-42" }` |

Tasks are isolated by the ID together with the client credentials. The per-request byte limit and duplicate blocking apply to every request, with or without a task ID.

### Docker

Compose publishes the gateway on host loopback `127.0.0.1:8787` only:

```sh
git clone https://github.com/wnzai/magpie-rust.git && cd magpie-rust
MAGPIE_RUST_UPSTREAM=https://api.anthropic.com docker compose up --build
curl --fail http://127.0.0.1:8787/healthz
```

See [deployment](docs/deployment.md) for release installation, containers, and health checks, [support matrix](docs/support-matrix.md) for platform coverage, and [architecture](docs/architecture.md) for the request path.

## Desktop app

Magpie-Rust Desktop (`app/`, Tauri 2) wraps the same `magpie-rust` binary. It starts and stops the gateway, writes the config the way `magpie-rust init` does, shows copyable setup commands for Claude Code, Codex and OpenCode, and edits budgets and the duplicate window. The dashboard polls the gateway's local `GET /api/status` every second: which `provider/model` or group each agent (Claude Code, Codex, OpenCode, Gemini CLI) uses, the provider pool with 429/503 counts, failover groups and recent failovers, the active profile, the usage ledger, per-task budget bars, p50/p99 latency, and recent requests with blocked ones in red and their reason. It follows the system light/dark theme and language (eight languages, switchable in the header).

<table><tr>
<td width="78%"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/app-dashboard-dark.png" />
  <img src="docs/screenshots/app-dashboard-light.png" alt="Magpie-Rust Desktop v0.12.3, real UI rendered with mock status data (not a live paid run): reversible client wiring, failover history, per-task budgets, and requests blocked locally." width="100%" />
</picture></td>
<td width="22%"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/phone-dark.png" />
  <img src="docs/screenshots/phone-light.png" alt="Phone breaker: pause new requests from your phone (mock.local)" width="100%" />
</picture></td>
</tr></table>

<sub>Magpie-Rust Desktop v0.12.3, real UI rendered with mock status data (not a live paid run): reversible client wiring, failover history, per-task budgets, and requests blocked locally.</sub>

[Magpie-Rust Desktop v0.12.6](https://github.com/wnzai/magpie-rust/releases/tag/v0.12.6) is available for macOS arm64 (`.dmg`), Windows x64 (`.msi` and setup `.exe`) and Linux x64 (`.AppImage` and `.deb`). The macOS `.dmg` is ad-hoc signed (`codesign --verify --deep --strict` passes, not Apple-notarized): use `install.sh --desktop` for a verified SHA-256 install without browser quarantine, or for browser `.dmg` downloads on macOS 15+ approve once in **System Settings → Privacy & Security → Open Anyway**. Windows installers are unsigned (verify `SHA256SUMS.txt`; SmartScreen may warn). The [Android Companion APK (`v0.12.6`, `versionCode=39`)](https://github.com/wnzai/magpie-rust/releases/download/v0.12.6/magpie-rust-android-v0.12.6-vc40-release.apk) is offline release-signed with a pinned certificate (see [`mobile/android/SIGNING.md`](mobile/android/SIGNING.md)). To build Desktop locally:

```sh
cargo build --release --locked
mkdir -p app/src-tauri/binaries
cp target/release/magpie-rust "app/src-tauri/binaries/magpie-rust-$(rustc -vV | sed -n 's/host: //p')"
cd app && npm ci && npx tauri build
```

`npm test` (vitest) and `npm run screenshots` (headless Chrome with mock status data) test the UI without opening a window; `cargo test` in `app/src-tauri` drives the real binary through init, start, status and stop.

### Status API

`GET /api/status` answers only loopback clients with a loopback `Host` header (other requests get `403`, which also blocks DNS-rebinding pages). It returns `version`, `uptime_s`, `config` (listen address, upstream and every budget setting), `upstream` (`reachable`, `target`, `connect_ms`, `error`, from a TCP probe every 10 s), `latency` (`samples`, `p50_ms`, `p99_ms` of forwarded requests), `tasks` (per task ID: `requests` and `input_bytes` as `used` / `limit` / `remaining`, plus `output_bytes` and `model_tokens`), `recent_requests` (the last 200: `method`, `path` without query string, `status`, `duration_ms`, `blocked`, `reason`, `task`), plus the pool fields: `providers` (name, protocol, models, priority, `enabled`, `api_key_source`, never the key itself), `groups` (strategy and ordered `provider/model` targets), `profiles` and `active_profile`, `agent_routes` (agent → `provider/model` or `group/name`), `gate` (phone breaker mode), `failovers`, and `usage_ledger` (requests, 429/503 counts, failovers and tokens by provider, group and agent). It never contains API keys, request bodies, query strings, or model text.

## Troubleshooting

Every message below is what Magpie-Rust prints. Rejections reach the client as HTTP `400` (or `502` for upstream failures) with `x-should-retry: false`, so Claude Code, Codex, and OpenCode show the message and stop instead of retrying.

| You see | Cause | Fix |
| --- | --- | --- |
| `magpie-rust: no upstream configured. Run magpie-rust init --upstream <URL> ...` | No config file, `--upstream`, or `MAGPIE_RUST_UPSTREAM` | Run `magpie-rust provider add ...` or `magpie-rust init --upstream <URL>` |
| `magpie-rust: 127.0.0.1:8787 is already in use, probably by another magpie-rust ...` | Port taken | Stop the other process or pass `--listen 127.0.0.1:<port>` (then update the client base URL) |
| `drop the trailing /v1: clients already send /v1/... paths` | `--upstream` ended in `/v1` | Use the base URL it suggests |
| stderr `upstream_unreachable` at start; client shows `502 Magpie-Rust: could not connect to the upstream ...` | Upstream down or wrong URL | Start the upstream or fix `--upstream`. Add `--retries 2 --max-attempts 3` to retry connection failures |
| `400 Magpie-Rust: request body is N bytes, over the per-request limit of 1048576 ...` | Long conversation exceeded `--max-request-bytes` (Claude Code's first turn is already about 90 KB) | Raise `--max-request-bytes` (up to 64 MiB), or compact the conversation |
| `400 Magpie-Rust: this task already used its 32 requests ...` / `... over its limit of ...` | Task budget used up | Start a new `X-Magpie-Task-Id`, or raise `--max-task-requests` / `--max-task-input-bytes` |
| `400 Magpie-Rust: identical request #4 inside the duplicate window ...` | The client sent the same body 4 times in 2 s, usually a retry loop | Investigate the loop. Raise `--max-identical-requests`, or set `--duplicate-window-ms 0` to disable |
| `400 Magpie-Rust: X-Magpie-Task-Id must be sent once, as 1-64 characters ...` | Bad task header | Fix the header value |

## Overhead

Measured on an Apple M5 (10 cores), historical v0.4.x release build, against an in-process mock upstream that replies instantly. Each request carries a 4 KiB body with `x-api-key`. The streaming reply is 22 Anthropic-style SSE events, each sent as its own chunk. "Direct" is the same client hitting the mock without Magpie-Rust. Medians of three runs:

**v0.4.x baseline** · [v0.12.3 ↗](docs/releases/v0.12.3.md#local-verification)

| Scenario | p50 direct | p50 via Magpie-Rust | p99 direct | p99 via Magpie-Rust | Throughput direct | Throughput via Magpie-Rust |
| --- | --- | --- | --- | --- | --- | --- |
| Non-streaming JSON | 35 µs | 87 µs (+51 µs) | 67 µs | 108 µs (+41 µs) | 39,300 req/s | 15,300 req/s |
| Streaming SSE | 201 µs | 285 µs (+82 µs) | 258 µs | 329 µs (+69 µs) | 23,000 req/s | 7,400 req/s |

Latency is 2,000 sequential requests after 200 warm-up requests, with default settings. Throughput is 32 concurrent connections for 5 s with `--duplicate-window-ms 0`, because the default duplicate tracker holds 4,096 distinct bodies per 2 s window and rejects with `duplicate_tracker_capacity` above about 2,000 new requests per second. Magpie-Rust's resident memory was 4.6 MiB idle and 5.6 MiB after the load runs. Next to a model call that takes hundreds of milliseconds, the added 50 to 90 µs is negligible.

Reproduce:

```sh
cargo build --release --locked
cargo run --release --locked --example overhead -- target/release/magpie-rust
```

## Configuration

Settings come from command-line flags first, then `MAGPIE_RUST_*` environment variables, then the config file (`$MAGPIE_RUST_CONFIG`, default `~/.config/magpie-rust/magpie-rust.env`, one `KEY=VALUE` per line). Run `magpie-rust serve --help` for descriptions.

| CLI flag | Env var | Default |
| --- | --- | --- |
| `--home` | `MAGPIE_RUST_HOME` | — |
| `--listen` | `MAGPIE_RUST_LISTEN` | `127.0.0.1:8787` |
| `--upstream` | `MAGPIE_RUST_UPSTREAM` | required |
| `--max-request-bytes` | `MAGPIE_RUST_MAX_REQUEST_BYTES` | 1,048,576 |
| `--max-task-requests` | `MAGPIE_RUST_MAX_TASK_REQUESTS` | 32 |
| `--max-task-input-bytes` | `MAGPIE_RUST_MAX_TASK_INPUT_BYTES` | 8,388,608 |
| `--duplicate-window-ms` | `MAGPIE_RUST_DUPLICATE_WINDOW_MS` | 2,000 (0 disables) |
| `--max-identical-requests` | `MAGPIE_RUST_MAX_IDENTICAL_REQUESTS` | 3 |
| `--max-attempts` | `MAGPIE_RUST_MAX_ATTEMPTS` | 1 |
| `--retries` | `MAGPIE_RUST_RETRIES` | 0 |
| `--shared-idempotency` | `MAGPIE_RUST_SHARED_IDEMPOTENCY` | `false` |
| `--failover-on-5xx` | `MAGPIE_RUST_FAILOVER_ON_5XX` | `false` |
| `--persist-sessions` | `MAGPIE_RUST_PERSIST_SESSIONS` | `false` |
| `--privacy` | `MAGPIE_RUST_PRIVACY` | `false` |
| `--share` | `MAGPIE_RUST_SHARE` | `false` |
| `--require-key-local` | `MAGPIE_RUST_REQUIRE_KEY_LOCAL` | `false` |
| `--anthropic-api-key` | `MAGPIE_RUST_ANTHROPIC_API_KEY` | unset (CLI/env only) |
| `--openai-api-key` | `MAGPIE_RUST_OPENAI_API_KEY` | unset (CLI/env only) |

Boolean environment variables (`MAGPIE_RUST_SHARED_IDEMPOTENCY`, `MAGPIE_RUST_FAILOVER_ON_5XX`, `MAGPIE_RUST_PERSIST_SESSIONS`, `MAGPIE_RUST_PRIVACY`, `MAGPIE_RUST_SHARE`, `MAGPIE_RUST_REQUIRE_KEY_LOCAL`, and `MAGPIE_RUST_NO_UPDATE_CHECK`) accept `true`/`false`, `1`/`0`, or `yes`/`no` (case-insensitive).

The full behavior reference, privacy boundary, and limitations are in [README.zh-CN.md](README.zh-CN.md).

## Behavior summary

- Forwarded responses carry `x-magpie-estimate-bytes` and `x-magpie-limit-bytes`, and task requests also carry `x-magpie-task-requests` and `x-magpie-task-input-bytes`.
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

[Image 2.5](assets) · [`brand/`](assets/brand) · `social-preview.png` · `demo-light.gif` · `demo-dark.gif`

## FAQ

<details>
<summary><strong>Will <code>magpie-rust connect</code> break or overwrite my Claude Code, Codex, or OpenCode config? How do I restore it?</strong></summary>

No. Before editing any client config, `magpie-rust connect` writes a lossless `.magpie-rust.bak` backup alongside a `.magpie-rust.json` ownership marker (close clients first), preserving existing file permissions while keeping backups/markers owner-only. Running `magpie-rust disconnect all` restores the exact original bytes and file permissions—or deletes the file if Magpie-Rust created it from scratch. If you edited the file after connecting, Magpie-Rust warns you instead of clobbering your changes.

</details>

<details>
<summary><strong>Does OpenAI ↔ Anthropic bridging or 503 failover mix or leak my API keys?</strong></summary>

Never. Same-protocol routes pass your original `Authorization` or `x-api-key` straight to the matching upstream. Cross-protocol bridges (`/bridge/v1/*`) and cross-protocol `503` failover **never** forward one provider's credentials to another provider—they require an independent `--anthropic-api-key` (`MAGPIE_RUST_ANTHROPIC_API_KEY`) or `--openai-api-key` (`MAGPIE_RUST_OPENAI_API_KEY`) supplied via CLI/env only. Keys are never written to `magpie-rust.env`, `/api/status`, or stderr logs.

</details>

<details>
<summary><strong>Does the phone circuit breaker need a cloud server or account?</strong></summary>

No. It runs strictly on your local LAN over HTTPS (`companion.py` on `:9443`) using a certificate trusted by your phone and a one-time QR code or link (24-hour `HttpOnly` session, zero provider keys on the phone). The gateway itself stays bound to `127.0.0.1:8787`, and the companion is read-only by default unless you explicitly enable `--control-dir`.

</details>

<details>
<summary><strong>Why keep a smaller scope than Magpie?</strong></summary>

Magpie-Rust focuses on being a `6.7 MiB` pure-Rust safety layer (`4.6 MiB` idle RAM, `+61 µs` JSON p50) that forwards upstream model IDs and `/v1/models` unchanged. It intentionally omits a drifting model catalog, plugin marketplace, MCP Hub, and automatic classifier so there is nothing extra to maintain or break.

</details>

<details>
<summary><strong>Why do local rejections return HTTP 400 instead of 429?</strong></summary>

Claude Code, Codex, and OpenCode treat `429` as a transient upstream rate limit and either retry in a loop or hide the reason. Returning `400` with `x-should-retry: false` stops the loop immediately and prints the exact flag to adjust. All CLI commands, config paths (`~/.config/magpie-rust/`), and `.magpie-rust.bak` backups use the unified `magpie-rust` naming, with automatic one-time migration for pre-v0.8.0 setups.

</details>

<details>
<summary><strong>What are the current known limitations of cross-protocol bridging and quota estimates?</strong></summary>

- Cross-protocol bridges intentionally fail closed (logged as `candidate_skipped` and exposed in `x-magpie-skipped-targets` / `x-magpie-failover-skipped`) on capabilities without a cross-protocol equivalent: audio blocks (`audio` / `input_audio`), non-equivalent server tools (`file_search`, `code_interpreter`, `computer_use_preview`, `image_generation`, `mcp`, Anthropic `computer_*` / `bash_*` / `text_editor_*`), `background: true`, `item_reference`, unknown or expired `previous_response_id` (not recorded in the local gateway session store), OpenAI server-side `file_id` references without inline data/URL, `/bridge/v1/responses/*` sub-resources, and unknown `include` options.
- OpenAI `strict: true` function schemas and `text.format` / `response_format` (`json_schema` / `json_object`) are bridged to Anthropic via normal `input_schema` plus explicit system JSON Schema constraints (rather than native constrained decoding).
- `magpie-rust quota` prioritizes real upstream usage (including SSE `message_delta.usage`, `response.completed.usage`, and auto-injected Chat `stream_options.include_usage`), records zero tokens on failed non-2xx responses without usage, and only falls back to `bytes / 4` when a 2xx upstream omits usage—explicitly flagging those rows with `estimated: true` in JSON and `EST` / `~` in the CLI table.

</details>

## Documentation

| Document | What it covers |
| --- | --- |
| [Release notes (`v0.12.6`)](docs/releases/v0.12.6.md) | Ledger recovery, compressed responses and usage dashboards |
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

## Related Projects & Upstream Credits

> **Upstream credit & disclaimer:** Thanks to [@yetone](https://github.com/yetone) and **[yetone/magpie](https://github.com/yetone/magpie)** for popularizing multi-provider CLI routing ergonomics. **Magpie-Rust is an independent open-source project and is not affiliated with or endorsed by `yetone/magpie`.** It focuses specifically on API-key, key-based coding-plan, and local-model users who want a `6.7 MiB` pure-Rust seatbelt with `5xx` anti-double-billing, per-task anti-loop budgets, and a phone kill-switch.

More open-source Rust & AI agent tools by [@wnzai](https://github.com/wnzai):

- **[UnRattle](https://github.com/wnzai/unrattle)** ([unrattle.online](https://unrattle.online/)) — Translate Anthropic Rattle (`.rt`) into idiomatic Rust Cargo projects in milliseconds (zero-install browser WASM + offline CLI). *(Pair with Magpie-Rust for your Rust-native AI toolchain.)*
- **[Curtain](https://github.com/wnzai/curtain)** — See and mask what computer-use agents see on your Mac screen (local audit and redaction layer for Skydive / Claude Computer Use).
- **[Parachute](https://github.com/wnzai/parachute)** — Automatically redact private text and screenshots locally before sending to AI, and scan web pages for hidden prompt injections.
- **[PortaPlug](https://github.com/wnzai/portaplug)** — Convert and run OpenAI/Codex plugins seamlessly in Claude Code, Cursor, and OpenCode.

Community · [LINUX DO](https://linux.do/)

[More tools ↗](https://github.com/wnzai) · [PixelPatch](https://github.com/wnzai/pixelpatch) · [Kerf3D](https://github.com/wnzai/kerf3d)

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

### **Saved you a `429` stall or a runaway agent bill? Drop a ⭐ Star!**

[![Star Magpie-Rust](https://img.shields.io/github/stars/wnzai/magpie-rust?style=for-the-badge&color=2563EB&labelColor=0B0B0E&label=Star%20Magpie-Rust)](https://github.com/wnzai/magpie-rust)

<sub>MIT Licensed · Pure Rust · Zero Telemetry · Independent project (not affiliated with yetone/magpie) · Made by <a href="https://github.com/wnzai">@wnzai</a></sub>

</div>

## License

[MIT](LICENSE)
