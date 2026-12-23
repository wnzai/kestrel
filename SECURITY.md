# Security policy

## Reporting a vulnerability

If GitHub displays **Report a vulnerability** in the repository’s
[Security tab](https://github.com/wnzai/magpie-rust/security),
use it to contact the maintainer privately. If the option is unavailable,
[open an issue requesting a private contact channel](https://github.com/wnzai/magpie-rust/issues/new).
Include only your preferred way to be contacted in that request. Keep
technical details, affected deployments and proof of concept private until
a channel is agreed.

Privately provide the affected version, platform, impact and minimal
reproduction using a local mock. Remove credentials, prompts, model output
and personal paths. Coordinate disclosure with the maintainer. Please check
the latest stable release and state whether older releases are also affected.

## Trust boundary

- The CLI listens on `127.0.0.1:8787` by default. Desktop restricts listening
  to loopback (`127.0.0.1` or `::1`). The CLI can override the bind address.
  Magpie-Rust has no built-in client authentication or TLS termination. Keep it
  local unless you provide access controls and transport protection.
- Any local process able to reach the gateway can make requests. The status
  API requires both a loopback peer and a loopback Host header. It exposes
  operational metadata including paths and upstream settings.
- Clients supply `Authorization` and `x-api-key`. Magpie-Rust forwards them
  unchanged to each attempted upstream and does not save those headers in
  configuration files or logs. Check the destination before connecting.
  Use HTTPS for remote upstreams. Keep keys out of URLs and shell history.
- Request bodies and prompts reach the upstream. Logs omit bodies, query
  strings, model text, raw task IDs and authentication headers. Review
  request paths, error messages and status data before sharing diagnostics.
- Budgets are process-local limits on request counts and input bytes.
  Restarting resets them. They do not enforce a monetary spending limit.

## Client backups and failover

The fallback list applies to both protocols. Every selected target can
receive prompts and credentials. Never add a server unless it is authorized
for both. A timeout can lead to duplicate processing and charges even if
the client sees just one reply. Use the default empty list for requests
that cannot safely be repeated.

`connect` backs up the full client configuration before replacing a file.
A pre-existing inline secret will also be present in its local
`.magpie-rust.bak`. Protect these files like the originals and never attach
them to a bug report. Keep credentials in the client's own secret store.

## Download verification

Use the [official releases](https://github.com/wnzai/magpie-rust/releases).
Compare the file’s SHA-256 with `SHA256SUMS.txt` for v0.3.0 and later.
The CLI installer checks the archive’s individual checksum. Hashes come
from the same release and cannot independently authenticate its publisher.

Desktop installers are unsigned. macOS Gatekeeper and Windows SmartScreen
may warn or block installation. Respect device policy. If you cannot verify
the source or a checksum differs, stop and report it. You can also
[build from source](CONTRIBUTING.md).
