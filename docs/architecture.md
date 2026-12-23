# Architecture

Magpie-Rust runs as one process with a default HTTP(S) upstream and optional routes. It listens on
`127.0.0.1:8787` by default and logs the bound address to stderr.

1. `GET /healthz` and `HEAD /healthz` are served locally. The endpoint reports process liveness and makes no upstream request.
2. For proxy requests, Magpie-Rust checks the request-body byte limit before forwarding. It tracks exact duplicates within a configurable window. Requests with `X-Magpie-Task-Id` also draw from an in-memory request-count and input-byte budget scoped to the task ID and the client's credentials (`Authorization` and `x-api-key`).
3. Magpie-Rust sends accepted requests to the configured upstream, preserving the client's `Authorization` and `x-api-key` and removing the Magpie-Rust task header. Connection failures can be retried within the configured attempt limits. The final HTTP response passes through.
4. SSE events retain their original byte order. An empty `tool_calls` completion on Chat, a Responses API SSE lifecycle violation or premature EOF before a terminal event (`response.completed`/`incomplete`/`failed`/`cancelled`), invalid bridged tool arguments, or an upstream disconnect interrupts the response and records `complete: false`. Streaming responses are never retried after delivery starts.

The stderr JSON events report request admission and response usage. Logs omit
queries, bodies, authorization headers, raw task IDs, and model text. Magpie-Rust
doesn't read secret files or send telemetry. Response bytes and any token
counts reported by the upstream are usage observations. Budget enforcement
uses request-body bytes and request counts.

All budget and duplicate state resets on restart. See the
[support matrix](support-matrix.md) for limits and the
[configuration reference](../README.md#configuration) for defaults.

## Routing

The fallback list is empty by default. The Anthropic override handles
`/v1/messages`. The OpenAI override handles `/v1/responses`, `/v1/responses/*`,
`/v1/chat/completions` and `/v1/models`. Other paths use the default.
Each new request starts at its primary. Same-protocol routes pass through
the request body unchanged, including the model, stateful parameters, and
reasoning options. Magpie-Rust serves `/v1/models` from configured providers and groups.

Explicit cross-protocol bridges (`/bridge/v1/messages`,
`/bridge/v1/chat/completions`, and `/bridge/v1/responses`) translate only
stateless text and function-tool subsets and fail closed on unsupported or
stateful semantics (such as `previous_response_id`, `conversation`,
`store: true`, `background: true`, `item_reference`, sub-resource endpoints,
built-in tools, and reasoning items). Cross-protocol failover on `503` (and
other pre-stream failover triggers) additionally requires an independent
target credential (`--anthropic-api-key` or `--openai-api-key`),
`--shared-idempotency`, and a non-empty `Idempotency-Key`, and never forwards
one provider's credentials to another provider.

Use `init` for initial setup or `configure --upstream URL` with the full
desired set of overrides to replace routing without changing budgets.
Omitting an override in `configure` clears it. Restart after saving. Flags,
environment and file values take precedence in that order when serving.

A connection can take up to 10 s. With another target available, Magpie-Rust
also limits the wait for response headers to 120 s. Connection retries are
per target. Only transport failures during connection, timeouts before
headers, 429, 502, 503, 504 and explicit quota errors in small 402/422
responses can advance the list. Each accepted client request consumes one
budget entry, even if more than one provider attempt occurs. A timeout
does not prove the first server did no work. Use only trusted, protocol-
and credential-compatible fallback servers.

`GET /api/status` exposes `upstreams` (TCP snapshots, not authorization
or model checks), `current_upstream` (last selected response),
`failover_count` and `failovers` (last 20 switches). The stderr `failover`
event contains origins, timestamp and reason, without paths or payloads.

## Client wiring

Close clients before editing. Restart them after changing their endpoints.
The CLI and Desktop use the same commands.

| Client | Default user file | Managed endpoint |
| --- | --- | --- |
| Claude Code | `~/.claude/settings.json` | `env.ANTHROPIC_BASE_URL` |
| Codex | `~/.codex/config.toml` | `openai_base_url` for the built-in OpenAI provider |
| OpenCode | `~/.config/opencode/opencode.json` | OpenAI and Anthropic provider `options.baseURL` |

Use standard JSON or TOML. Custom Codex providers require manual setup.
Profile, project and environment overrides can supersede these user files.
`doctor` reports the managed files, not a live session with the client.
The gateway config search order is MAGPIE_RUST_CONFIG, XDG_CONFIG_HOME,
HOME/.config, then Windows APPDATA and USERPROFILE/.config.
Use `--home DIR` or `MAGPIE_RUST_HOME` for isolation, including on init and serve.

Each file is replaced atomically. All selected changes are checked before
writing, but separate files do not share a filesystem transaction. Keep
the adjacent backup and marker until disconnect. If a client edits its
file, compare it with the backup, preserve your edits separately and
restore the managed version before disconnecting, or merge manually.
