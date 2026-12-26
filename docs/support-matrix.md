# Support matrix

The release workflow targets the platforms below. Availability depends on
the assets attached to a published GitHub Release.

| Platform | Release build target | Archive | Install |
| --- | --- | --- | --- |
| Linux x86_64 | `x86_64-unknown-linux-gnu` on Ubuntu 22.04 | `.tar.gz` | `scripts/install.sh` |
| macOS arm64 | `aarch64-apple-darwin` on macOS 15 | `.tar.gz` | `scripts/install.sh` |
| macOS x86_64 | `x86_64-apple-darwin` on macOS 15 | `.tar.gz` | `scripts/install.sh` |
| Windows x86_64 | `x86_64-pc-windows-msvc` on Windows Server 2022 | `.zip` | Verify and extract manually |

The release jobs run the localhost mock tests and check the CLI on their
respective runners. Other OS versions, architectures, and Linux libc variants
are outside the release matrix.

## Gateway behavior covered by localhost tests

| Capability | What the tests exercise |
| --- | --- |
| HTTP forwarding | Loopback default, JSON request and response, authorization forwarding, status errors |
| Budgets | Single-request limits for sized and chunked bodies, cumulative task request and byte caps, atomic admission |
| Duplicate requests | Rejection within a configurable window |
| SSE | Exact byte order, interrupted upstream, empty Chat tool completion, Responses API SSE lifecycle and truncation checks |
| Cross-protocol bridges & failover | Bidirectional Messages ↔ Chat and stateless Responses → Messages (text, multi-tool, JSON/SSE), fail-closed rejection of stateful Responses operations, credential isolation, idempotency-gated 503 failover |
| Observability | JSON and SSE usage logging, local `/healthz` response |

## Limits

- Optional per-protocol destinations, ordered backups and process-local state, with up to 4096 tasks and 4096 active duplicate digests.
- Quotas use input bytes and request counts. Response bytes and upstream-reported tokens are recorded as usage.
- SSE must be uncompressed and individual events have a 1 MiB limit. Usage extraction from JSON inspects up to 1 MiB of uncompressed response data.
- Magpie-Rust has no built-in listener authentication or TLS termination.
