# Changelog

All notable changes to Magpie-Rust are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Dates use UTC.

## [Unreleased]

## [0.12.6] - 2026-12-26

### Fixed

- **Custom `--listen` lifecycle & client port mismatch diagnostics** — `magpie-rust up --listen <addr>` now persists the active managed gateway address so `status`, `doctor`, `quota`, and `tail` report the running address and PID instead of falling back to `127.0.0.1:8787` and showing `Stopped`. When bound clients still point to a different port, `status` and `doctor` warn about the mismatch and show the re-bind command.
- **Startup error surfacing & boolean environment variables** — `magpie-rust up` now surfaces the actual child `serve` error (such as invalid CLI/environment values) instead of only the trailing `For more information, try '--help'.` line. All boolean `MAGPIE_RUST_*` environment variables (`MAGPIE_RUST_SHARED_IDEMPOTENCY`, `MAGPIE_RUST_FAILOVER_ON_5XX`, `MAGPIE_RUST_PERSIST_SESSIONS`, `MAGPIE_RUST_PRIVACY`, `MAGPIE_RUST_SHARE`, `MAGPIE_RUST_REQUIRE_KEY_LOCAL`) now accept `true`/`false`, `1`/`0`, and `yes`/`no` (case-insensitive), documented in the READMEs.
- **Local JSON validation on same-protocol passthrough** — `POST /v1/messages`, `POST /v1/chat/completions`, and `POST /v1/responses` now reject empty bodies, invalid JSON, and non-object JSON locally with HTTP `400` (`invalid_request_json`, `x-should-retry: false`) before contacting any upstream or recording upstream quota, without affecting valid large or streaming requests.

### Changed

- Updated the CLI, Desktop, Android Companion (versionCode 40), installer, website, and documentation to 0.12.6.

## [0.12.5] - 2026-12-26

### Fixed

- **Usage recovery (#69)** — Rebuilding usage state skips individual malformed JSONL lines, including invalid UTF-8. Quota and tail retain valid entries.
- **Gateway (#69)** — Decode stacked gzip, Brotli and deflate responses in reverse order, including mixed-case headers, x-gzip and raw deflate. Shared memory limits and chunked buffering protect against oversized responses.
- **Privacy (#69)** — Strip client cookies before forwarding to named providers, redact refresh tokens and show only provider origins in status. Serve favicon requests locally.
- **Usage displays (#69)** — Show cooldown countdowns, clear expired limits, distinguish client requests from upstream attempts and label unpriced models. Cost estimates are for reference.
- **Dashboard (#69)** — Switch between English and Chinese and between light and dark themes. Narrow screens show stacked bars and the desktop request table spans the full width.

### Changed

- Added a macOS x86_64 CLI archive and updated the CLI, Desktop, Android Companion (versionCode 39), installer and documentation to 0.12.5.

## [0.12.4] - 2026-12-26

### Fixed

- **Linked configuration (#70)** — Provider and profile changes, setup, Desktop settings, sessions and Companion gate updates preserve symbolic links. Atomic writes replace the final target in its own directory and preserve its permissions. Dangling links and read-only targets produce errors.
- **Client configuration (#70)** — Connecting and disconnecting Claude Code, Codex, OpenCode and Gemini preserves linked files. Disconnect restores the original bytes from backups.
- **Usage ledger (#72)** — Snapshot and reset writes preserve links. Reset clears linked usage data in place and checks targets before advancing the epoch.
- **Windows Desktop (#71)** — Fixed the Windows build of the shared configuration writer.

### Changed

- Updated the CLI, Desktop, Android Companion (versionCode 38), installer and documentation to 0.12.4.

## [0.12.3] - 2026-12-26

### Fixed

- **Gateway startup and diagnostics (#66)** — Use `magpie-rust up --listen 127.0.0.1:18799` to override both `MAGPIE_RUST_LISTEN` and the configured address. Port conflict hints include a runnable command. Doctor recommends setup for an empty registry, flags missing API key variables and suggests starting a stopped gateway for bound clients.
- **Client restoration and installation (#66)** — Disconnect reports skipped clients separately. The installer suggests `~/.zprofile` for zsh on macOS. Published CLI size figures reflect the arm64 build.
- **Codex subscription imports (#67)** — New imports recommend `gpt-5.6-luna` first. All eight READMEs explain OAuth import and token storage.
- **Codex profiles (#67)** — Custom providers use `magpie-rust.config.toml` with `codex --profile magpie-rust`. For a legacy managed profile, run `magpie-rust disconnect codex` and bind again.

### Changed

- Updated the CLI, Desktop, Android Companion (versionCode 37), installer and documentation to 0.12.3.

## [0.12.2] - 2026-12-26

### Fixed

- **Compressed upstream response decompression (`Content-Encoding: gzip`, `deflate`, `br`) (`Cargo.toml`, `src/lib.rs`, `tests/audit_regressions.rs`, #64)**: Enabled pure-Rust `gzip`, `deflate`, and `brotli` decompression in `reqwest` so when an upstream ignores `Accept-Encoding: identity` and returns compressed JSON or SSE responses, Magpie-Rust decompresses the payload first, validates JSON/SSE integrity, translates cross-protocol responses cleanly, records exact token usage and USD cost (`estimated: false`), strips `Content-Encoding`, and sets accurate `Content-Length` consistently across same-protocol and cross-protocol routes.
- **Truncated/corrupt compressed payloads & unsupported `Content-Encoding` guard (`src/lib.rs`, #64)**: Truncated or corrupted `gzip`/`deflate`/`br` streams and valid compressed payloads wrapping truncated JSON now return `502 Bad Gateway` with `0` successes and `0` tokens under existing failover rules; unsupported encodings (such as `zstd`) on non-streaming JSON or SSE responses explicitly return `502 Bad Gateway` (`unsupported_content_encoding` / `unsupported_sse_encoding`) instead of silently falling back to byte-estimated tokens.

### Changed

- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode` 35 → 36, `versionName=0.12.2`), `scripts/install.sh`, website, and 8-language READMEs to `0.12.2`.

## [0.12.1] - 2026-12-25

### Fixed

- **Truncated non-streaming JSON body guard (`src/lib.rs`, `src/bridge.rs`, `src/gemini.rs`, #62)**: Buffered and validated non-streaming 2xx JSON responses across same-protocol (`/v1/messages`, `/v1/chat/completions`, `/v1/responses`) and all cross-protocol bridge routes using a unified validator. Truncated responses closed cleanly with `Connection: close` (no `Content-Length`) or mismatched `Content-Length` now return `502 Bad Gateway` (`invalid_upstream_json` / `upstream_body_error`), record an error with `0` tokens and `$0` cost instead of `success: 1` with estimated tokens, and follow existing failover replay rules (`--failover-on-5xx` / `--shared-idempotency` + `Idempotency-Key` / `GET`/`HEAD`) without replaying succeeded responses.
- **Failover group HTTP 429 `Retry-After` account cooldowns (`src/observability.rs`, `src/lib.rs`, `src/status.rs`, `src/ledger.rs`, `src/background.rs`, #62)**: Parsed RFC 9110 `Retry-After` headers (delay-seconds and IMF-fixdate / RFC 850 / asctime HTTP-dates, capped at `3600s`) on HTTP 429 responses to cool down and skip rate-limited accounts in failover and multi-key groups until automatic expiry recovery. When all accounts in a group are cooling down, the gateway returns `429 Too Many Requests` immediately with the shortest remaining `Retry-After`, and exposes active cooldowns in `/api/status`, `/api/quota`, `magpie-rust status`, and `magpie-rust quota`.
- **Prompt cache pricing verification & bridged cache token preservation (`src/pricing.rs`, `src/lib.rs`, `tests/audit_regressions.rs`, #62)**: Verified prompt cache read (`0.1×` Anthropic/DeepSeek/GPT-5) and cache creation (`1.25×` Anthropic) ledger math with unit and end-to-end regression tests, and preserved upstream cache read/write token counts across non-streaming cross-protocol bridge responses.

### Changed

- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode` 34 → 35, `versionName=0.12.1`), `scripts/install.sh`, website, and 8-language READMEs to `0.12.1`.

## [0.12.0] - 2026-12-25

### Added

- **Real-time token, cache & cost observability (`magpie-rust quota`, `src/observability.rs`, `src/ledger.rs`, #59)**: Added `--today`, `--7d`, `--30d`, `--by-model`, `--by-client` (`Claude Code` / `Codex` / `OpenCode` / `Gemini` / `Generic`), `--by-account`, `--export csv|json`, and `--watch` (`--interval`, default `2s`) with cache read/write savings (`$ saved`), hourly/daily burn rate (`$/hr`, `tok/min`), and daily-limit ETA while preserving backward-compatible `--json`.
- **Live request trace tail & protected observability endpoints (`magpie-rust tail`, `src/lib.rs`, #59)**: Added a 200-entry sanitized in-memory request ring buffer (metadata only, zero request/response bodies or keys), `magpie-rust tail` (`-n`, `-f/--follow`, `--json`, `--errors-only`), protected `GET /api/quota`, `GET /api/recent`, `GET /api/events` (JSON & SSE), and built-in `GET /dashboard`.
- **Passive upstream rate-limit capture & unified 80%/90% alerts (`src/observability.rs`, `src/status.rs`, #59)**: Passively captures `anthropic-ratelimit-*` (including unified 5h/7d windows), `x-ratelimit-*`, `x-codex-primary-*` / `x-codex-secondary-*`, and `retry-after` headers with unified 80% warning / 90% critical alerts across CLI, API, Desktop dashboard, and Tauri system tray / macOS menu bar.
- **Desktop & Web Dashboard polish, theme toggle & UI audit guards (`app/ui/`, `site/`, #58, #59)**: Added OAuth subscription status/expiry/refresh telemetry, hybrid `SUB → API` failover chain visualization, channel-aware upgrade cards, `Today / 7d / All` observability meters, `Errors only` stream filter, one-click CSV export, light/dark theme toggle, WCAG AA contrast fixes across all 8 locales, and automated multi-viewport UI & zero-PII CI checks.

### Fixed

- **OAuth thundering-herd refresh, size cap, timeout & lazy backup refresh (`src/oauth.rs`, `src/lib.rs`, #57)**: Coalesced concurrent refreshes when `access_token` is absent, enforced a `256 KiB` cap on OAuth refresh responses (both `Content-Length` and streaming), bounded refresh timeout by `min(upstream_timeout_secs, 15s)`, and deferred backup OAuth refreshes lazily to dispatch time.
- **Truncated Codex SSE & phantom task-ledger token accounting (`src/oauth.rs`, `src/usage.rs`, #57)**: Required an explicit terminal Responses SSE event (`response.completed` / `incomplete` / `failed`) instead of fabricating `200 OK` on truncated Codex streams (now returns `502`), and stopped recording partial input tokens into `task::Ledger` on incomplete streams.
- **Multi-process registry locking & Windows concurrent read/write hardening (`src/registry.rs`, `src/oauth.rs`, `src/import.rs`, `src/pricing.rs`, `src/share.rs`, #57, #60)**: Serialized mutating CLI commands and OAuth refresh writebacks behind exclusive `0600` `magpie.lock`, added best-effort shared locking on registry reads (never creating lock files in read-only directories), and added bounded Windows transient `ERROR_ACCESS_DENIED` / `ERROR_SHARING_VIOLATION` retries on atomic `persist` and reads.

### Changed

- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode` 33 → 34, `versionName=0.12.0`), `scripts/install.sh`, website, and 8-language READMEs to `0.12.0`.

## [0.11.0] - 2026-12-25

### Added

- **Pure-Rust official OAuth subscription accounts (`magpie-rust auth import|status|refresh`, `src/oauth.rs`, `src/import.rs`, `src/lib.rs`)**: Imports official CLI OAuth credentials from Codex (`~/.codex/auth.json`), Claude (`~/.claude/.credentials.json`), Gemini (`~/.gemini/oauth_creds.json`), and original Magpie (`~/.config/magpie/logins.json`) into `0600` `magpie.json` with `--dry-run`, `--overwrite`, and `--json`, strictly redacting tokens, account IDs, and emails from stdout/stderr/status/logs. Performs proactive near-expiry refresh and reactive single-flight `401` refresh behind a per-provider async mutex with atomic `0600` writeback.
- **Hybrid subscription-first + API Key fallback failover (`src/lib.rs`, `src/registry.rs`)**: Routing groups can place OAuth subscription providers ahead of API Key providers; `429`/quota exhaustion or refresh errors cleanly fail over to the API Key fallback with accurate `x-magpie-provider` attribution and split quota accounting, automatically returning to the subscription account once it recovers.
- **ChatGPT Codex OAuth backend forwarding (`src/oauth.rs`, `src/lib.rs`, `src/bridge.rs`)**: Shapes `/v1/responses` and cross-protocol Claude Code `/v1/messages` requests for ChatGPT's Codex backend (`Authorization: Bearer`, `ChatGPT-Account-Id`, `OpenAI-Beta`, `originator`), handling both streaming and non-streaming responses.
- **Install-channel-aware update checks (`src/update.rs`)**: Detects Homebrew, Cargo, install-script, Windows ZIP, and Desktop install channels to print matching upgrade commands without silent updates.

### Fixed

- **Treat truncated OpenAI `/v1/chat/completions` SSE streams as incomplete (`src/sse.rs`, `src/lib.rs`)**: Added `sse::Mode::ChatCompletions` so OpenAI chat SSE streams that close cleanly after partial chunks without a `finish_reason`, `data: [DONE]`, or error event fail with `incomplete_chat_stream` and record `errors += 1` with zero billed/estimated tokens instead of counting as `success` with estimated output tokens.

### Changed

- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode` 32 → 33, `versionName=0.11.0`), `scripts/install.sh`, website, and 8-language READMEs to `0.11.0`.

## [0.10.1] - 2026-12-25

### Fixed

- **Reject unknown `<provider>/<model>` prefixes with friendly HTTP `400` (`src/lib.rs`, `src/registry.rs`)**: Unknown provider prefixes no longer silently fall through to a fixed agent route or legacy default upstream; returns structured `unknown_provider` guidance while preserving wildcard (`<provider>/*`), `passthrough`, and explicitly listed vendor-namespaced models.
- **Prevent double-counted quota tokens on SSE mid-stream disconnect + retry (`src/ledger.rs`)**: Failed/incomplete completions (`failed == true` or non-2xx) record zero input/output tokens in `UsageLedger::record_completion` (consistent with `cost_usd = 0.0`), preventing aborted `message_start` input tokens from being billed twice on retry.
- **Enforce 1 MiB response body cap in upstream `quotaGroups` probes (`src/upstream_quota.rs`)**: Rejects oversized `Content-Length` and chunked quota probe bodies immediately with a readable `response body too large (exceeds 1 MiB)` error instead of buffering unbounded payloads into memory.

### Changed

- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode` 31 → 32, `versionName=0.10.1`), `scripts/install.sh`, website, and 8-language READMEs to `0.10.1`.

## [0.10.0] - 2026-12-25

### Added

- **One-click migration from original Magpie (`magpie-rust import-magpie`, `src/import.rs`)**: Supports `--from <path>` (defaults to `~/.config/magpie/providers.json`), `--dry-run`, `--overwrite`, and `--json`. Imports `anthropic`, `openai`, and `responses` (`openai-responses`) providers, strips trailing `/v1` from base URLs, deduplicates and merges `key` + `keys` into multi-key failover pools, preserves model lists and `quotaGroups`, writes `magpie.json` with `0600` permissions on Unix, and never echoes raw keys.
- **Single-provider multi-key failover & routing (`src/registry.rs`, `src/lib.rs`, `src/routes.rs`, `src/sse.rs`)**: Automatically rotates to the next configured key on `429`, `401`, `403`, and quota-exhausted responses on the same provider (even for POST requests without `Idempotency-Key`); parses and strips `<provider>/<model>` prefixes across `/v1/responses`, `/v1/messages`, and `/v1/chat/completions` (including passthrough mode); auto-matches bare model names against imported provider model lists; and tolerates trailing `data: [DONE]` after `response.completed` in Responses SSE streams.
- **Upstream `quotaGroups` probing (`src/upstream_quota.rs`, `src/ledger.rs`)**: Evaluates generic JSON path expressions (e.g. `$info.spend`, `$info.max_budget`, array indices) against configured provider quota endpoints with short timeouts, `Bearer` + Anthropic `x-api-key` fallback, secret redaction, and graceful degradation, surfaced automatically in `magpie-rust quota` and `quota --json` (skip with `--offline` / `--no-upstream`).
- **Validation matrix (`tests/matrix.rs`)**: Added high-concurrency mixed-protocol zero-ledger-deviation tests, fault-storm idempotency/truncation/timeout/hot-switch tests, and complex client config byte-exact restoration tests.

### Changed

- **Gateway hot-path performance optimizations (`src/sse.rs`, `src/bridge.rs`, `src/gemini.rs`, `src/registry.rs`, `src/ledger.rs`, `src/usage.rs`)**: Eliminated redundant SSE JSON re-parsing and heap allocations on single-`data:` events, switched `RegistryStore` resolution to reuse an already-acquired snapshot per request without extra lock/`stat()` syscalls, and coalesced burst `usage-state.json` rewrites while keeping `usage.jsonl` durable and crash-recoverable via `jsonl_bytes`.
- **Client wiring & proxy resilience (`src/clients.rs`)**: Claude Code wiring merges `127.0.0.1,localhost,::1` into `env.NO_PROXY` so shell `HTTP_PROXY`/`HTTPS_PROXY` cannot break local gateway traffic, suppresses external `apiKeyHelper` while wired to a gateway-managed target (restored byte-for-byte via `.magpie-rust.bak` on `disconnect`), and preserves existing `modelPicker.options` when binding non-Claude models; Codex CLI emits standard `[model_providers.magpie-rust]` tables coexisting cleanly with existing `[model_providers.*]` sections.
- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode` 30 → 31, `versionName=0.10.0`), `scripts/install.sh`, website, and 8-language READMEs to `0.10.0`.

## [0.9.13] - 2026-12-25

### Fixed

- **Keep gateway forwarding alive and ledger intact under disk-full (`ENOSPC`) / broken-pipe (`EPIPE`) conditions (`src/paths.rs`, `src/ledger.rs`, `src/lib.rs`, `src/routes.rs`, `src/usage.rs`, `src/status.rs`, `src/clients.rs`, `src/sessions.rs`)**: Replaced runtime `eprintln!` calls with a non-panicking stderr writer so full-disk `magpie-rust.log` writes never panic or poison mutexes; rolled back partial `usage.jsonl` appends on write error via `set_len` to prevent half-written lines; synchronized `magpie-rust quota` with the running gateway's `/api/status` (matched by `state_path`) so buffered events stay visible while full and flush immediately once space returns; and stripped `.tmp*` suffixes from `clients.rs` and `sessions.rs` atomic-write errors.

### Changed

- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode` 29 → 30, `versionName=0.9.13`), `scripts/install.sh`, website, and 8-language READMEs to `0.9.13`.

## [0.9.12] - 2026-12-25

### Fixed

- **Strip `.tmp*` tempfile path suffix from atomic-write errors (`src/paths.rs`, `src/registry.rs`, `src/ledger.rs`)**: Unwrap `tempfile`'s `PathError` to the underlying OS error so `magpie.json`, `usage-state.json`, and `usage-reset.epoch` write failures report only the target path and OS error (e.g. `cannot write .../magpie.json: Permission denied (os error 13)`).

### Changed

- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode` 28 → 29, `versionName=0.9.12`), `scripts/install.sh`, website, and 8-language READMEs to `0.9.12`.

## [0.9.11] - 2026-12-25

### Fixed

- **Recover usage ledger and report readable errors after read-only directory failures (`src/ledger.rs`, `src/registry.rs`)**: When the config/usage directory becomes read-only (`chmod 555`), the gateway now emits structured `usage_ledger_write_failed` diagnostics to stderr instead of silently ignoring write errors, keeps forwarding requests without corrupting existing files, buffers pending `usage.jsonl` lines (bounded at 4,096) and lazily acquires `usage.lock` once write permissions return so `usage.jsonl`, `usage-state.json`, and live `quota --reset` stay consistent. `magpie.json` save failures now explicitly name `magpie.json` in the error message.

### Changed

- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode` 27 → 28, `versionName=0.9.11`), `scripts/install.sh`, website, and 8-language READMEs to `0.9.11`.

## [0.9.10] - 2026-12-25

### Fixed

- **Synchronize `magpie-rust quota --reset` with a running gateway (`src/ledger.rs`)**: `quota --reset` now acquires an exclusive `usage.lock`, bumps an atomic `usage-reset.epoch` file, and removes `usage.jsonl` / `usage-state.json`. The running gateway checks the epoch under the same lock before recording events or serving `/api/status` and quota queries, clearing its in-memory ledger and rolling window events so stale pre-reset counts are never resurrected and concurrent requests around a reset are never lost or double-counted.

### Changed

- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode` 26 → 27, `versionName=0.9.10`), `scripts/install.sh`, website, and 8-language READMEs to `0.9.10`.

## [0.9.9] - 2026-12-25

### Fixed

- **Detect premature EOF and mid-event truncation on Anthropic `/v1/messages` SSE streams (`src/sse.rs`, `src/lib.rs`)**: added `sse::Mode::Messages` so direct and bridged Anthropic SSE streams that close before `message_stop` or `error` (including clean HTTP/1.1 EOF after partial chunks) abort the downstream stream with `incomplete_messages_stream` and record the request as failed in `quota` without replaying to another upstream.
- **Return readable `504 header_timeout` errors and allow configuring upstream header timeout (`src/lib.rs`, `src/bridge.rs`)**: upstream header timeouts now return `error.type = "api_error"` and `error.code = "header_timeout"` with an actionable message stating the timeout duration and explaining that POST requests are not replayed; added `--upstream-timeout-secs` / `MAGPIE_RUST_UPSTREAM_TIMEOUT_SECS` (default `120`).

### Changed

- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode` 25 → 26, `versionName=0.9.9`), `scripts/install.sh`, website, and 8-language READMEs to `0.9.9`.

## [0.9.8] - 2026-12-25

### Fixed

- **Preserve dotfiles symlinks across `connect`, agent binding, `use <profile>`, and `disconnect` (`src/clients.rs`)**: when a client config (e.g. `~/.codex/config.toml` or `~/.claude/settings.json`) is a symlink pointing to a regular file (such as `~/dotfiles/...`), Magpie-Rust now resolves the target file and updates/restores it atomically while keeping the symlink itself intact (preserving both relative/absolute link targets and target file permissions). Dangling symlinks and symlinks pointing to directories/non-files fail cleanly with a readable error without modifying or deleting the symlink.
- **Serialize concurrent client config wiring with per-client advisory locks (`src/clients.rs`)**: concurrent `connect`, `disconnect`, and agent-wiring commands on the same client config now coordinate via an exclusive lock under the Magpie-Rust config directory (`locks/<hash>.lock`), preventing `File exists (os error 17)` races and protecting `.magpie-rust.bak` backups.

### Changed

- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode` 24 → 25, `versionName=0.9.8`), `scripts/install.sh`, website, and 8-language READMEs to `0.9.8`.

## [0.9.7] - 2026-12-25

### Fixed

- **Preserve client config file permissions across `connect`, `use <profile>`, and `disconnect` (`src/clients.rs`)**: atomic writes for existing Codex, Claude Code, OpenCode, and Gemini CLI (including `.env`) config files now preserve the original Unix permission bits (e.g. `0644`, `0640`) and record `"mode"` in `.magpie-rust.json` so `disconnect` restores both exact bytes and original permissions. Backup (`.magpie-rust.bak`) and marker (`.magpie-rust.json`) files remain restricted to owner-only (`<= original mode`, `0600`), newly created files default to `0600`, and Windows remains cleanly supported.

### Changed

- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode` 23 → 24, `versionName=0.9.7`), `scripts/install.sh`, website, and 8-language READMEs to `0.9.7`.

## [0.9.6] - 2026-12-25

### Fixed

- **Read-only client config protection (`src/clients.rs`)**: `connect`, `disconnect`, and direct agent wiring (`wire_target` / `wire_passthrough`) now verify write permissions on existing client config files before creating `.magpie-rust.bak` or `.magpie-rust.json`. Read-only files (e.g. `chmod 444`) return a clear permission error without overwriting the file or leaving stray backups/temp files behind.
- **Stale gateway lease recovery after `SIGKILL` (`src/background.rs`)**: `magpie-rust up` now checks whether the OS-managed `.running` file lock is actually held before failing on a leftover `magpie-rust.pid`, cleaning up stale leases from `kill -9`/crashed gateways automatically so `up` recovers cleanly.

### Changed

- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode` 22 → 23, `versionName=0.9.6`), `scripts/install.sh`, website, and 8-language READMEs to `0.9.6`.

## [0.9.5] - 2026-12-24

### Fixed

- **Codex & Gemini `.env` CRLF preservation during wiring**: `src/clients.rs` now preserves `\r\n` line endings when wiring CRLF Codex `config.toml` and Gemini `.env` files while keeping byte-exact restoration on `disconnect`.
- **Passthrough group binding & profile switching (`src/registry.rs`)**: `bind_agent` and `magpie-rust use <profile>` now detect passthrough providers and passthrough-containing groups via `Registry::target_uses_passthrough`, merging the redundant `claude group/sub-fallback --no-wire && magpie-rust connect claude` two-step setup into `magpie-rust claude group/sub-fallback` and preventing profile switches from leaking `ANTHROPIC_MODEL` / placeholder tokens into passthrough wiring.
- **`magpie-rust up` startup error diagnostics (`src/background.rs`)**: startup failures (such as a port conflict) now surface the concrete error line from the gateway log directly on stderr alongside the log path.
- **Desktop Doctor false port conflict & `registry_error` visibility (`app/ui/src/main.js`)**: Desktop Diagnostics now honors `gateway_running: true` (showing the running gateway instead of `Port in use`) and displays `registry_error` when `magpie.json` is corrupt.
- **Desktop Gemini CLI wiring parity (`app/src-tauri/src/gateway.rs`, `app/ui/src/main.js`, `app/ui/src/snippets.js`)**: enabled `gemini` connect/disconnect in the Desktop sidecar bridge, UI controls, and manual setup snippets to match CLI and Dashboard status.

### Changed

- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode` 21 → 22, `versionName=0.9.5`), `scripts/install.sh`, website, and 8-language READMEs to `0.9.5`.

## [0.9.4] - 2026-12-24

### Fixed

- **Android Companion status bar icon contrast & dynamic edge-to-edge insets (#35)**: enforced dark status bar icons on `#F4F6F3` across both system light and dark modes (raising dark-mode Android 15 status bar contrast from `1.01:1` to `5.62:1`) and applied dynamic `WindowInsets` (`statusBars`, `navigationBars`, `displayCutout`) so first-launch and paired content never collides with system bars.
- **Android Companion dark-mode bottom navigation bar contrast (#36)**: added a native bottom-inset `#1C2021` scrim sized to `WindowInsets.Type.navigationBars().bottom` in System Dark Mode with `setNavigationBarContrastEnforced(false)` so native light 3-button (`9.67:1`) and gesture (`14.14:1`) indicators stay cleanly readable while keeping light-mode native dark icons (`8.65:1` / `5.62:1`) and the top status bar fix intact.
- **`tests/management.rs` ephemeral port reuse race (#37)**: kept test listeners bound simultaneously while allocating distinct loopback ports and serialized reservation-to-bind sequences within `tests/management.rs`.

### Changed

- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode` 20 → 21, `versionName=0.9.4`), `scripts/install.sh`, website, 8-language READMEs, and Homebrew tap formula to `0.9.4`.

## [0.9.3] - 2026-12-24

### Added

- **Non-intrusive stable-release update checks (CLI, Desktop, Android)**:
  - **CLI (`magpie-rust update`)**: manual check (`--json`, `--auto on|off`, `--skip <ver>`, `--clear-skip`), install-method detection (Homebrew / `install.sh` / Windows ZIP / Cargo), non-silent upgrade commands, and pipeline-safe interactive `stderr`-only reminders (skipped on non-TTY, `--json`, `serve`, `CI`, and `MAGPIE_RUST_NO_UPDATE_CHECK=1`) backed by a detached 24 h cache refresh.
  - **Desktop GUI**: dismissible/skippable update banner, Settings → Updates card with manual check, copyable upgrade command, and auto-check opt-out toggle, plus tray menu entry and official release URL validation.
  - **Android Companion**: `UpdatePolicy` + non-intrusive update banner (Download / Skip / Dismiss), manual check button, and auto-check toggle (3 s timeout, 24 h cooldown, HTTP 403/429 backoff, zero user/device/pairing data sent).
  - **Privacy & safety invariants**: strict stable SemVer filtering (drafts & prereleases ignored), static `User-Agent` with zero telemetry, strict 3 s timeout, offline non-blocking, and zero silent installation.

### Fixed

- **Desktop ↔ CLI setup interoperability**: Desktop `config::load` now falls back to enabled providers in `magpie.json` (written by `magpie-rust setup` / `provider add`) instead of forcing the unconfigured wizard; `save_settings` and `configure` create `magpie-rust.env` cleanly without disturbing `magpie.json`.
- **Desktop detection of CLI-managed `magpie-rust up` gateway**: Desktop now recognizes an already-running loopback gateway on the configured address, renders live `/api/status` immediately, and stops CLI-managed gateways via `magpie-rust down`.
- **Desktop installer metadata & i18n**: set `bundle.publisher` (`wnzai`) and `bundle.homepage` in `tauri.conf.json` (fixing `Author`/`Maintainer: github` in Windows `.msi` and Linux `.deb`); fixed Simplified Chinese `upstreamUrl` label in `app/ui/src/i18n.js`.
- **Mobile LAN PWA cache refresh**: bumped Service Worker cache (`magpie-rust-shell-5`) with `skipWaiting()` so host upgrades refresh cached assets immediately.
- **Install & Gatekeeper documentation**: removed unnecessary `xattr -dr com.apple.quarantine` from `scripts/install.sh --desktop`; updated macOS 15+ Gatekeeper guidance (**System Settings → Privacy & Security → Open Anyway**), Windows SmartScreen notes, Android APK size, and first-time upgrade instructions for `v0.9.2` and earlier users.

### Changed

- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode` 19 → 20, `versionName=0.9.3`), `scripts/install.sh`, website, 8-language READMEs, and Homebrew tap formula to `0.9.3`.

## [0.9.2] - 2026-12-24

### Fixed

- **`magpie-rust doctor` false port conflict on managed gateway**: when the listening port is occupied by the gateway managed by the current home (verified via PID file + `/api/status` PID match, or `/healthz` + active `.running` lease lock when local status requires a key), `doctor` now reports `✓ Gateway running on <listen> (PID <n>)` and no longer suggests `magpie-rust down`. External processes and gateways belonging to another `HOME` continue to report `✗ Port <listen> is already in use`.
- **`magpie-rust doctor` upstream coverage**: `Upstreams` now probes and lists all enabled providers from `magpie.json` (plus any distinct env/route upstreams) instead of only the highest-priority provider.

### Changed

- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode` 18 → 19, `versionName=0.9.2`), `scripts/install.sh`, website, 8-language READMEs, and Homebrew tap formula to `0.9.2`.

## [0.9.1] - 2026-12-24

### Added

- **LAN sharing & per-caller API keys/quotas (`magpie-rust share`, `magpie-rust key`)**:
  - `magpie-rust share on [--listen 0.0.0.0:8787] [--require-key-local]`, `share off`, `share status` (off by default; prints detected LAN address on enable).
  - `magpie-rust key add <name> [--daily-tokens N] [--monthly-usd X] [--models a,b]`, `key list`, `key remove`. Raw caller keys (`mgp_...`) are printed once on creation and stored strictly as SHA-256 hashes; verified with constant-time comparison and never written to logs.
  - Non-loopback requests require a valid caller key (`401` if missing/invalid; loopback `127.0.0.1` is exempt unless `--require-key-local` is set). Exceeding daily token or monthly USD caps returns `429` with `limit_name`, `reset_at`, `reset_in_seconds`, and `Retry-After`. `quota` and `quota --json` add a **By Caller** summary.
  - When LAN sharing is enabled, `GET /api/status` also requires a valid caller key for non-loopback requests (and locally if `--require-key-local` is set) and never exposes keys or hashes. The phone kill-switch keeps its separate LAN HTTPS pairing auth (`companion.py` on `:9443`).
- **`pace` routing strategy (`routing=pace`)**: orders enabled group targets by `remaining_quota / seconds_until_reset` (highest first) using each provider's `--quota-limit <tokens>` and `--quota-reset daily|weekly|monthly` together with windowed usage from `UsageLedger`, burning accounts with more headroom or nearer reset first (distinct from `usage`, which ranks by lowest cumulative tokens).
- **Published metrics CI guard (`docs/benchmarks.json` + `scripts/check-metrics.py`)**: validates Cargo version, arithmetic consistency, and every `MiB` and `×`/`倍`/`배` benchmark figure across all 8 READMEs, `site/index.html`, `site/languages.js`, and SVG banners in CI.

### Changed

- **Unified all published benchmark figures across 8 languages, banners, social preview, and website**: aligned on actual v0.9.1 macOS arm64 binary (`5.5 MiB`, `20×` smaller vs `yetone/magpie` `v0.1.7254` `111.1 MiB`), idle RSS (`4.6 MiB`), post-load RSS (`5.6 MiB`), and Desktop DMG (`6.1 MiB`, `7.4×` smaller vs `44.5 MiB`).
- **Website & comparison table updates**: added **LAN sharing + per-caller quotas** and **`pace` routing** rows across all 8 READMEs and website, plus a localized **Privacy & Sharing** section in `site/index.html` and `site/languages.js`.
- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode` 17 → 18, `versionName=0.9.1`), `scripts/install.sh`, website, 8-language READMEs, and Homebrew tap formula to `0.9.1`.

## [0.9.0] - 2026-12-24

### Added

- **Interactive onboarding wizard (`magpie-rust setup`)**: guides provider selection (built-in presets + custom), API key input or detected environment variable selection, installed coding-agent auto-detection (`claude`, `codex`, `opencode`, `gemini`), direct model or failover/usage routing group creation, automatic `up` + short live smoke test, and 3 actionable next steps. Supports `--yes` + flags for scripts and CI.
- **In-memory privacy redaction (`magpie-rust privacy on|off|status`, off by default)**: replaces API keys, PEM private keys, JWT/Bearer tokens, emails, Luhn-validated payment cards, and checksum-validated ID numbers with stable session-scoped placeholders (`{{API_KEY_xxxx}}`, `{{EMAIL_xxxx}}`, etc.) so prompt caches stay warm, then restores original values across JSON, split-chunk SSE streams, streamed tool-call arguments, and cross-protocol bridges. Original values live strictly in memory (never written to disk or logs). Session redaction/restoration counts appear in `status`, `quota`, and `/api/status`.
- **Built-in model pricing table & cost tracking (`magpie-rust price list|set|remove`, `quota`)**: ships public list prices (Anthropic, OpenAI, DeepSeek, Google Gemini, Moonshot Kimi, Zhipu GLM, Ollama) with per-`<provider>/<model>` overrides (`magpie-rust price set <provider/model> --input $/M --output $/M`). Adds a `COST` column to `quota` across Totals, By Provider, By Group, and By Agent, plus `cost_usd` in `quota --json`.
- **Least-used routing strategy (`routing=usage`)**: new `usage` group strategy routes each request to the enabled target with the lowest accumulated token usage (falling over automatically on `429` / `503` / connect errors).

### Changed

- **Streamlined CLI & actionable errors**: `--help` now shows only the primary workflow grouped into **Start**, **Routing**, and **Observe**; legacy overlapping commands (`init`, `configure`, `connect`, `profile`, `serve`) remain available as hidden aliases with stderr tips pointing to the new commands. All error paths include the next command to run (e.g., port-in-use suggests `magpie-rust down` or `--listen`).
- **README & website polish**: shortened the 2 AM intro across all 8 languages to 2 concise sentences (details moved into the body), replaced the duplicate H1 inside `assets/banner-*.svg` with selling-point metrics, ensured crisp full-vector `mark.svg` rendering in the site nav, removed unused `assets/hero-*` and `scripts/brand/hero.py`, and updated all 8-language comparison tables with Privacy Redaction, Cost Tracking, and `usage` Routing.
- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode` 16 → 17, `versionName=0.9.0`), `scripts/install.sh`, website, 8-language READMEs, and Homebrew tap formula to `0.9.0`.

## [0.8.1] - 2026-12-24

### Changed

- **New Magpie-Rust mark** (`assets/brand/`): a flat, left-facing magpie whose tail ends in three routing strands, middle strand rust orange `#F74C00`. Applied to the 8-language README tops (language bar → 88 px mark → title → tagline), website navigation, hero badge, favicon, Apple touch icon, web manifest and social preview, README banners and showcase, Desktop hero, Tauri icons, and the Companion PWA icons.
- **macOS menu-bar icon** is now a monochrome template image.
- **Android Companion** gets an adaptive launcher icon (foreground + background). Package ID `io.kestrel.companion` and the release key are unchanged; `versionCode` 15 → 16.
- Bumped Cargo, Desktop, Companion (`versionName=0.8.1`), `scripts/install.sh`, website, 8-language READMEs, and Homebrew tap formula to `0.8.1`.

### Fixed

- **Missing Android APK in releases**: v0.8.0 had no APK because the release workflow never produced one. Added `scripts/release-apk.sh` (offline build, sign, pinned-certificate check, upload, round-trip verify) and an `android-apk` job in `release.yml` that fails the release when the APK or its `.sha256` is missing. Attached the v0.8.0 APK to its release.

### Removed

- Previous bronze kestrel and orange-tile bird artwork (`assets/logo*`, `assets/icon.png`, `mobile/web/logo-mark-*.png`) and `scripts/brand/export.sh`.

## [0.8.0] - 2026-12-24

### Changed

- **Complete Magpie-Rust rename**: unified crate/package (`magpie-rust` / `magpie_rust`), CLI binary (`magpie-rust`), environment variables (`MAGPIE_RUST_*`), request/response headers (`X-Magpie-*`), config/backup/gate paths (`~/.config/magpie-rust/`, `.magpie-rust.bak`, `.magpie-rust.json`, `magpie-rust.gate`), status route (`/api/status`), Docker/Compose, `install.sh`, release archives, Tauri desktop app (`io.github.wnzai.magpie-rust`, `binaries/magpie-rust`), Companion (`Magpie-Rust Companion`, `__Host-magpie`, `magpie-rust-debug.apk`; Android package ID preserved for signing continuity), docs, website, and 8-language READMEs.
- **Removed legacy `kestrel` binary alias** and `install.sh` alias installation.
- **Automatic one-time migration (`src/legacy.rs`)**: first run automatically migrates legacy `~/.config/kestrel/`, `*.kestrel.bak`, `*.kestrel.json`, and `KESTREL_*` environment variables (emitting a one-line stderr notice) so upgrading users can still restore configs byte-for-byte with `magpie-rust disconnect`. Added a CI `git grep -i kestrel` gate enforcing zero legacy references outside `src/legacy.rs`, `tests/legacy.rs`, and historical changelog/release entries (plus preserved Android package/signing IDs).
- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode=15`, `versionName=0.8.0`), `scripts/install.sh`, website, 8-language READMEs, and Homebrew tap formula to `0.8.0`.

### Added

- **`GET /v1/models` gateway model discovery**: returns configured `provider/model` entries and `group/<name>` pools in both Anthropic and OpenAI formats.
- **Claude Code gateway discovery & context window configuration**: `magpie-rust claude <target>` sets `CLAUDE_CODE_ENABLE_GATEWAY_MODEL_DISCOVERY=1`, `CLAUDE_CODE_MAX_CONTEXT_TOKENS`, and `modelPicker.options` (`behavesAs`) for custom/group routes, eliminating unrecognized-model context window warnings; `disconnect` restores everything byte-for-byte.
- **Gemini GenerateContent ingress bridge (`src/gemini.rs`)**: translates `/v1beta/models/<model>:generateContent` and `:streamGenerateContent?alt=sse` (JSON & SSE, tools, system instructions) to Anthropic Messages and OpenAI Chat Completions, paired with valid `~/.gemini/settings.json` + lossless `~/.gemini/.env` wiring.

### Fixed

- **Codex CLI 0.180.0 compatibility**: `magpie-rust codex <target>` configures a `[model_providers.magpie-rust]` HTTP Responses provider (`requires_openai_auth = false`) avoiding WebSocket fallback loops, and the Responses → Anthropic bridge flattens Codex `type: "namespace"` tools.
- **OpenCode 1.19.6 compatibility**: Chat Completions → Anthropic bridge accepts `cache_control` fields on `system`, `user`, `assistant`, and `tool` messages, and `magpie-rust opencode <target>` writes a local placeholder `apiKey` in `provider.magpie-rust.options`.

## [0.7.4] - 2026-12-23

### Fixed

- **Explicit parse errors for corrupted `magpie.json`**: `serve`, `up`, `status`, `quota`, `use`, `profile`, `provider`, `group`, `save`, and agent shortcut commands (`claude`/`codex`/`opencode`/`gemini`) now all fail non-zero with the consistent `invalid <path>: <serde error> at line N column M` message plus recovery guidance (fix the file or restore `magpie.json` from a backup), instead of treating a broken registry as empty configuration or pointing users to `init` / logs. Corrupted `magpie.json` files are never overwritten or modified.
- **`magpie-rust doctor` resilience on corrupted `magpie.json`**: `doctor` continues running all checks without aborting, prints a dedicated `✗` line reporting the unparseable `magpie.json` path and line/column (and exposes `registry_error` under `--json`), stops falsely claiming `No upstream or provider configured`, and preserves existing behavior when `magpie.json` does not exist.

### Changed

- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode=14`, `versionName=0.7.4`), `scripts/install.sh`, website, 8-language READMEs, and Homebrew tap formula to `0.7.4`.

## [0.7.3] - 2026-12-23

### Fixed

- **Default config path (`~/.config/magpie-rust/`) with legacy compatibility**: fresh installations now default to `~/.config/magpie-rust/magpie-rust.env`, while existing `~/.config/kestrel/` directories continue to be read automatically (`~/.config/kestrel/kestrel.env`). Updated `magpie-rust --help` to document the new default and legacy fallback, with unit and integration tests for both fresh `HOME` and existing legacy directories.
- **Website Star button count & fallback**: navbar, hero, and footer Star buttons fetch `stargazers_count` from `api.github.com/repos/wnzai/magpie-rust` with a 10-minute `localStorage` cache and fall back cleanly to the `"Star"` label instead of a `★` placeholder when offline or rate-limited.
- **Website hero subtitle & 8-language README sync**: replaced the outdated `(no OAuth subscription login)` subtitle across all 8 languages with consistent same-agent subscription passthrough wording (no cross-agent OAuth sharing).

### Changed

- Bumped Cargo, Desktop (`app`), Android Companion (`versionCode=13`, `versionName=0.7.3`), `scripts/install.sh`, website, 8-language READMEs, and Homebrew tap formula to `0.7.3`.

## [0.7.2] - 2026-12-23

### Fixed

- **macOS `.dmg` code signature**: `desktop.yml` now re-signs the sidecar and `Magpie-Rust Desktop.app` bundle ad-hoc (`codesign --force --deep --sign -`), rebuilds a clean UDZO `.dmg` with an `/Applications` symlink, and gates CI/Release on mounting the final `.dmg` and passing `codesign --verify --deep --strict` (previously linker-signed Mach-O failed with `code has no resources but signature indicates they must be present`).
- **User-visible legacy `kestrel` naming**: `doctor` fixes, `scripts/install.sh` next steps, CLI help, and error messages now consistently use `magpie-rust` instead of `kestrel`.
- **`--home` / `MAGPIE_RUST_HOME` environment preservation**: isolating config under `--home` / `MAGPIE_RUST_HOME` no longer wipes explicit environment overrides such as `MAGPIE_RUST_FAILOVER_ON_5XX`.

### Added

- **Human-readable CLI checklists with `--json`**: `magpie-rust doctor`, `magpie-rust disconnect`, `magpie-rust connect`, and `magpie-rust status` now output readable `✓` / `✗` checklists and next-step commands by default while preserving machine JSON via `--json`.
- **Canonical `MAGPIE_RUST_*` env vars, `X-Magpie-Task-Id`, and `.magpie-rust.bak` backups**: added `MAGPIE_RUST_HOME`, `MAGPIE_RUST_FAILOVER_ON_5XX` (and full `MAGPIE_RUST_*` aliases), `X-Magpie-Task-Id`, and `.magpie-rust.bak` / `.magpie-rust.json` markers while keeping legacy `KESTREL_*`, `X-Kestrel-Task-Id`, and `.kestrel.bak` / `.kestrel.json` fully backward-compatible (with regression tests).
- **Same-agent subscription passthrough (`--auth passthrough` / `magpie-rust claude passthrough`)**: forwards a client's own `Authorization` / `x-api-key` verbatim to its same-protocol official endpoint without storing or logging credentials, adds anti-loop budgets, duplicate blocking, phone kill-switch, and optional `429` failover to an API-key backup group (cross-protocol passthrough is blocked to respect ToS and isolate credentials).
- **Zero-quarantine macOS Desktop installer (`install.sh --desktop`)**: downloads and SHA-256 verifies the macOS `.dmg` via `curl` (no browser quarantine flag) and installs `Magpie-Rust Desktop.app` ready to double-click.
- **Built-in `openrouter` preset** and verified free-to-start Quick Start examples (`ollama`, `gemini`, `openrouter`).
- **Homebrew Tap (`wnzai/homebrew-tap`)**: install via `brew install wnzai/tap/magpie-rust` on macOS arm64 and Linux x86_64, with automatic tap update in `release.yml` (when `HOMEBREW_TAP_TOKEN` is configured) and manual update instructions in `docs/deployment.md`.
- **Community health files**: added `CODE_OF_CONDUCT.md`, `.github/ISSUE_TEMPLATE/` (bug report & feature request forms), and `.github/PULL_REQUEST_TEMPLATE.md`.
- Offline release-signed Android Companion APK (`magpie-rust-android-v0.7.2-vc12-release.apk` + `.sha256`, `versionCode=12`, `versionName=0.7.2`).

### Changed

- Updated all 8-language READMEs and the GitHub Pages site with honest API-key / coding-plan / local-model positioning, explicit subscription sign-in & "Who it's for" rows in the comparison table, macOS first-open instructions (`right-click -> Open` / `xattr -dr com.apple.quarantine`), and clear non-affiliation notice with `yetone/magpie`.

## [0.7.1] - 2026-12-23

### Added

- **Multimodal image & PDF document bridging** (#16): translates Anthropic `image` (base64 & URL) ↔ OpenAI Chat `image_url` and Responses `input_image`, and Anthropic `document` (base64/URL PDF) ↔ OpenAI Chat `file` and Responses `input_file` (including Claude Code `tool_result` media attachments).
- **Strict function tools & structured outputs across protocols** (#16): degrades OpenAI `strict: true` function schemas and `text.format` / `response_format` (`json_schema` and `json_object`) into Anthropic `input_schema` + explicit system constraints compatible with both `thinking` and user `tools`.
- **Bidirectional web search mapping** (#16): maps OpenAI `web_search` / `web_search_preview` / `web_search_options` ↔ Anthropic `web_search_20250305` (including Anthropic `server_tool_use` / `web_search_tool_result` ↔ Responses `web_search_call` in JSON and SSE); non-equivalent server tools (`file_search`, `code_interpreter`, etc.) remain visibly skipped.
- **Bidirectional thinking ↔ reasoning (JSON & SSE)** (#16): maps Anthropic `thinking` / `redacted_thinking` blocks → OpenAI Responses `reasoning` summary items (`summary_text` + optional `encrypted_content`) and OpenAI Chat `reasoning_content` in both JSON and SSE, and adds `MessagesToResponses` plus reverse Chat `reasoning_content` / Responses `reasoning` → Anthropic `thinking` blocks.
- **Local Responses session store** (#16): bounded, TTL-expiring local gateway session store (`src/sessions.rs`, in-memory by default + optional atomic disk persistence via `--persist-sessions` / `--session-store-path`, `--session-ttl-secs`, `--session-max-entries`) that records `/v1/responses` turns and expands `previous_response_id`, `store=true`, and `conversation` chains into full Anthropic `messages` during cross-protocol bridging and failover.
- **Real upstream quota usage & `estimated` markers** (#16): auto-injects `stream_options.include_usage=true` on pooled Chat SSE, extracts usage from `message_start`/`message_delta`, `response.completed`, and Chat usage chunks (including Anthropic cache input tokens), avoids estimating tokens on failed non-2xx requests, and explicitly flags `bytes/4` fallbacks with `estimated: true` in `usage.jsonl` / `quota --json` and `EST` / `~` in `magpie-rust quota`.
- Offline release-signed Android Companion APK (`magpie-rust-android-v0.7.1-vc11-release.apk` + `.sha256`, `versionCode=11`, `versionName=0.7.1`, updated in-app title to `Magpie-Rust Companion`).

### Kept fail-closed (visible skip)

- Audio blocks (`audio` / `input_audio`), non-equivalent server tools (`file_search`, `code_interpreter`, `computer_use_preview`, `image_generation`, `mcp`, Anthropic `computer_*`/`bash_*`), `background: true`, `item_reference`, unknown/expired `previous_response_id`, OpenAI server-side `file_id` references without inline data/URL, and `/bridge/v1/responses/*` sub-resources remain fail-closed with `candidate_skipped` logs and `x-magpie-skipped-targets` / `x-magpie-failover-skipped` headers.

## [0.7.0] - 2026-12-23

### Added

- Pure-Rust `magpie-rust` CLI binary (with `kestrel` preserved as a backward-compatible alias): named multi-provider pools (`provider add/list/show/remove`), failover and weighted round-robin routing groups (`group add/list/remove`), direct agent binding shortcuts (`claude|codex|opencode|gemini <provider/model | group/name>`), scene profiles (`save` / `use` / `profile`), and a persisted usage/429/503/failover ledger (`quota`).
- Explicit `--failover-on-5xx` (`KESTREL_FAILOVER_ON_5XX`) opt-in flag for unkeyed group 5xx failover, plus visible `x-magpie-skipped-targets` and `x-magpie-failover-skipped` diagnostic headers and `candidate_skipped` / `failover_blocked` stderr events.
- Offline release-signed Android Companion APK (`magpie-rust-android-v0.7.0-vc10-release.apk` + `.sha256`, `versionCode=10`, `versionName=0.7.0`).

### Fixed

- **Real Claude Code `?beta=true` group routing bypass** (#13): provider/group dispatch now matches on URL path only and forwards query strings verbatim on same-protocol routes (previously `/v1/messages?beta=true` bypassed pools and hit default upstream with `model: "group/..."`).
- **Real Claude Code & Codex CLI 0.179.0 cross-protocol bridging and silent backup drops** (#13): Messages → Chat now accepts array `system`, `cache_control`, `metadata`, `context_management`, `output_config`, `top_k`, `tool_result` arrays/mixed blocks, empty `tools`, and maps `thinking` / `output_config.effort` → `reasoning_effort`; Responses → Messages now maps `reasoning.effort` → Anthropic `thinking`, degrades `include: ["reasoning.encrypted_content"]`, `text.verbosity`, `prompt_cache_key`, `client_metadata`, and prior `reasoning` items, and skips Anthropic `thinking` blocks in JSON/SSE with contiguous `output_index`. Skipped backups are now logged (`candidate_skipped`) and surfaced in `x-magpie-skipped-targets` / `x-magpie-failover-skipped` headers.
- **Unkeyed group 5xx POST replay** (#13): group POST failover now switches automatically by default only on guaranteed-unprocessed failures (`connect_failed`, HTTP `429`, `402`/`422` quota exhausted); ambiguous `500`/`502`/`503`/`504` and read timeouts require `--shared-idempotency` + `Idempotency-Key` or explicit `--failover-on-5xx`.
- Hardened client config JSON patching for empty/whitespace-only files (#13).

### Changed

- Desktop dashboard redesigned in a white / cool-black theme and wired to the `/api/status` pool fields: agent routes (Claude Code, Codex, OpenCode, Gemini CLI), provider pool with 429/503 counts, failover groups, profiles, usage ledger and phone breaker state.
- Website rebuilt as a white / cool-black page with a manual theme toggle and an interactive stage: a macOS window (agent → `provider/model`, group 429 failover, profile switch, quota bars) next to an iPhone with the PAUSE button and four scene buttons.
- Release title and primary asset naming migrated to `Magpie-Rust v0.7.0` (`magpie-rust-*` CLI archives, desktop installers, and Android APK), while keeping `kestrel` inside CLI archives and `scripts/install.sh` backward-compatible with older tags.
- Refined all 8 language READMEs and the GitHub Pages site to `v0.7.0` with verified binary size (`4.7 MiB`) and 60 passing Rust tests.

## [0.6.0] - 2026-12-22

### Added

- Bidirectional **Messages ↔ Chat** cross-protocol bridges (`/bridge/v1/messages` and `/bridge/v1/chat/completions`) and a stateless **OpenAI Responses API → Anthropic Messages** bridge (`/bridge/v1/responses`) for common text and multi-tool workflows (JSON and SSE).
- Pass-through `/v1/responses` SSE lifecycle and disconnect validation (`response.created` through terminal `response.completed`/`incomplete`/`failed`/`cancelled`, open/close item pairing, `function_call` JSON arguments, premature EOF detection).
- Independent upstream credentials (`--anthropic-api-key` / `KESTREL_ANTHROPIC_API_KEY`, `--openai-api-key` / `KESTREL_OPENAI_API_KEY`) with strict cross-provider credential isolation and idempotency-gated safe 503 failover across Chat ↔ Messages and stateless Responses → Messages.
- Offline local Android release signing workflow (`mobile/android/build-release.sh`) with certificate pinning (`mobile/android/release-cert.sha256`), shipping a release-signed Android Companion APK (`kestrel-android-v0.6.0-vc9-release.apk` + `.sha256`).

### Changed

- Reject unsupported and stateful `/bridge/v1/responses` operations (`previous_response_id`, `conversation`, `store: true`, `background: true`, `item_reference`, sub-resource paths, server-side tools, `reasoning`, `strict: true` schemas, structured `text.format`/`verbosity`, media blocks) explicitly with HTTP 400 and `x-should-retry: false` rather than dropping fields silently.
- Route `/v1/responses/*` to `--openai-upstream` for same-protocol pass-through without cross-protocol fallback.
- Align all eight README translations and the GitHub Pages site to `v0.6.0`, the official `https://wnzai.github.io/kestrel/` website entry, and dynamic GitHub Stars badge.

## [0.5.1] - 2026-12-22

- Refresh download links, packaging labels, localized onboarding and social cards. No change to gateway behavior.

## [0.5.0] - 2026-12-22

- [v0.5.0](docs/releases/v0.5.0.md) adds an opt-in Messages to Chat adapter, desktop tray and paired LAN dashboard with optional controls. Dispatched writes now require shared idempotency for failover.

## [0.4.1] - 2026-12-22

### Fixed

- On Windows, keep the launcher's inherited standard pipes out of the
  background gateway so captured commands can reach EOF immediately.
- Bound startup retries by elapsed time. Test captured and inherited streams,
  PID cleanup and immediate restart with per-command deadlines.
- Run the Rust suite on Windows Server 2022 on pushes and pull requests.

## [0.4.0] - 2026-12-22

### Added

- Start a detached gateway with `kestrel up`, inspect it with `kestrel status --json`
  and drain it with `kestrel down`. A managed child watches its own PID file.
- Keep an existing custom Codex provider active. `kestrel connect codex` adds
  an opt-in profile and reports `codex --profile kestrel`.
- New desktop icons, light and dark artwork, and a headless desktop walkthrough
  across the website and eight README translations.

### Changed

- Size-optimized release builds with thin LTO and stripped symbols.
  See [measurements and limitations](docs/releases/v0.4.0.md).

## [0.3.0] - 2026-12-22

### Added

- Optional Anthropic and OpenAI routes plus ordered, explicit fallback URLs.
  Each request starts at its selected primary. Connection failures, pre-header
  timeouts, HTTP 429/502/503/504 and explicit 402/422 quota exhaustion can
  advance the route. Empty successes and started streams never trigger replay.
- Per-target TCP checks, last response target and recent failover events in
  the local status API, structured logs and the eight-language desktop UI.
- Reversible endpoint setup for Claude Code, Codex and OpenCode through
  `connect`, `disconnect` and `doctor`. Existing model lists and reasoning
  settings stay under client control. Desktop uses the same CLI sidecar.
- Two live Responses API checks with `codex/gpt-6.2-sol` returned HTTP 200
  and OK. Direct forwarding took 1.71 s and one timeout-driven switch took
  8.91 s. Each response reported 5,507 input and 5 output tokens, matching
  the task ledger. Local over-budget checks returned HTTP 400 in under 3 ms.
  These are individual observations including upstream time.

### Fixed

- Honor an explicit HOME before Windows APPDATA in both CLI and Desktop.
  The previous Windows release test inherited a roaming profile and looked
  for generated snippets in a different directory. The v0.2.0 tag exists,
  but its release workflow did not publish installers.
- Keep the setup and settings forms stable while the dashboard refreshes.

## [0.2.0] - 2026-12-22 (tag only)

### Added

- Kestrel Desktop for macOS arm64, Windows x64 and Linux x64. The Tauri 2 app
  bundles the CLI, guides first-time setup, starts and stops the gateway,
  provides client commands and edits budgets and duplicate detection.
- A loopback-only `GET /kestrel/status` endpoint and dashboard showing task
  budgets, upstream connectivity, latency percentiles and recent requests.
- Eight languages across the README, website and desktop app, with system
  light and dark themes, new artwork, a terminal demo and desktop screenshots.
- `kestrel init` writes the environment file, Codex profile and OpenCode
  configuration. Local replay tests cover Claude Code, Codex and OpenCode.
- A reproducible benchmark. On one Apple M5 with a local mock, median overhead
  was +51 µs p50 JSON and +82 µs p50 SSE, with 15.3k / 7.4k req/s respectively
  and 3.6–5.8 MiB RSS. See the [methodology](README.md#overhead).
- A combined CLI and desktop release with per-archive checksums and a shared
  SHA256SUMS.txt, plus contribution and security guides.

### Changed

- CLI archives use platform names within each release. The installer still
  supports the v0.1.0 and v0.1.1 asset names and explains how to update PATH.
- Rust 1.88 is the declared minimum and is checked in CI.
- Budget and duplicate rejections now return HTTP 400 with actionable flag
  guidance and `x-should-retry: false` to avoid client retry loops.
  Connection failures return 502 when retries run out.

### Fixed

- Count input tokens reported by Anthropic at the start of an SSE stream.
- Explain missing upstream settings, redundant URL suffixes and busy ports
  on startup, and warn when the upstream cannot be reached.

## [0.1.1] - 2026-12-21

### Fixed

- Include `x-api-key` alongside `Authorization` when isolating task budgets
  and duplicate request digests. Clients using different Anthropic keys
  no longer share a task budget or block one another's identical requests.

## [0.1.0] - 2026-12-21

### Added

- Initial Rust gateway for one OpenAI- or Anthropic-compatible upstream.
  Loopback binding by default, credential forwarding, request and task
  limits, duplicate detection and bounded connection retries.
- JSON and SSE forwarding, interrupted-stream and empty tool-call checks,
  structured usage logs, a health endpoint and local integration tests.
- CLI archives for three platforms, checksums, shell installer, Docker
  Compose, deployment documentation and a static website.

[Unreleased]: https://github.com/wnzai/magpie-rust/compare/v0.7.0...HEAD
[0.7.0]: https://github.com/wnzai/magpie-rust/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/wnzai/magpie-rust/compare/v0.5.1...v0.6.0
[0.5.1]: https://github.com/wnzai/kestrel/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/wnzai/kestrel/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/wnzai/kestrel/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/wnzai/kestrel/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/wnzai/kestrel/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/wnzai/kestrel/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/wnzai/kestrel/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/wnzai/kestrel/releases/tag/v0.1.0
