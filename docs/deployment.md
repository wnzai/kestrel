# Deployment

## Install via Homebrew (macOS arm64 / Linux x86_64)

```sh
brew install wnzai/tap/magpie-rust
magpie-rust --version
```

The formula lives in [`wnzai/homebrew-tap`](https://github.com/wnzai/homebrew-tap) (`Formula/magpie-rust.rb`).

### Updating the Homebrew formula manually

The `Release` workflow automatically updates `wnzai/homebrew-tap` when the `HOMEBREW_TAP_TOKEN` repository secret (a PAT with `contents: write` on `wnzai/homebrew-tap`) is configured. If that secret is not set, update `Formula/magpie-rust.rb` manually after publishing a release:

1. Download `SHA256SUMS.txt` from the GitHub Release and copy the SHA-256 hashes for `magpie-rust-macos-arm64.tar.gz` and `magpie-rust-linux-x86_64.tar.gz`.
2. In `wnzai/homebrew-tap`, update `version`, both `url` tags, and both `sha256` values in `Formula/magpie-rust.rb`.
3. Commit and push to `main`, then verify with `brew update && brew upgrade wnzai/tap/magpie-rust && magpie-rust --version`.

## Install a GitHub Release

Once a version is available under [GitHub Releases](https://github.com/wnzai/magpie-rust/releases),
run `curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh`
(or `sh scripts/install.sh` from a checkout) on Linux x86_64 or macOS arm64.
Pass a release tag to select a version, or let the script use the latest
published version. It checks the downloaded archive against its matching
`.sha256` file before installing to `~/.local/bin/magpie-rust`. Set
`MAGPIE_INSTALL_DIR` to change the destination.

### macOS Desktop DMG (verified curl install or browser download)

To install or upgrade `Magpie-Rust Desktop.app` on macOS arm64 via verified HTTPS download (no browser quarantine attached; existing configuration in `~/.config/magpie-rust` is preserved):

```sh
curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh -s -- --desktop
```

The `.dmg` is ad-hoc signed (`codesign --verify --deep --strict` passes), **not** Apple Developer ID signed or Apple-notarized (`spctl -a -vv` reports rejected). If you downloaded the `.dmg` in a browser instead and dragged `Magpie-Rust Desktop.app` to `/Applications`:

- **macOS 15 Sequoia and newer (including macOS 26):** Apple removed the right-click → Open override for quarantined unnotarized apps. Double-click `Magpie-Rust Desktop.app` once (dismiss the Gatekeeper warning), then open **System Settings → Privacy & Security**, scroll to Security, and click **Open Anyway**.
- **macOS 11–14:** Right-click `Magpie-Rust Desktop.app` → **Open** → confirm **Open**.
- Or install via the verified `curl ... install.sh | sh -s -- --desktop` command above (checks `SHA256SUMS.txt` before installing and does not trigger browser quarantine).

### Windows x86_64

- **Desktop (`.msi` / `.exe`):** Both installers are currently **unsigned** (no Authenticode certificate), so Microsoft Defender SmartScreen may display *"Windows protected your PC"*. Verify the SHA-256 hash against `SHA256SUMS.txt` first (`Get-FileHash -Algorithm SHA256 .\magpie-rust-desktop-windows-x64.msi`), then choose **More info → Run anyway** if the hash matches.
- **CLI (`.zip`):** Download `magpie-rust-windows-x86_64.zip` and `magpie-rust-windows-x86_64.zip.sha256` from the same release. In PowerShell, run `Get-FileHash -Algorithm SHA256 .\magpie-rust-windows-x86_64.zip`, compare its hash with the checksum file, extract with `Expand-Archive`, and run `.\magpie-rust.exe --version`.

### Linux x86_64

- **Desktop (`.AppImage` / `.deb`):** Verify against `SHA256SUMS.txt` (`sha256sum --ignore-missing -c SHA256SUMS.txt`). For `.AppImage`, run `chmod +x magpie-rust-desktop-linux-x64.AppImage && ./magpie-rust-desktop-linux-x64.AppImage`. For `.deb`, install with `sudo apt install ./magpie-rust-desktop-linux-x64.deb`.
- **CLI (`.tar.gz`):** Use `install.sh` (verifies `.sha256` and installs to `~/.local/bin/magpie-rust`) or Homebrew (`brew install wnzai/tap/magpie-rust`).

### Android Companion (`.apk`)

The official APK is offline release-signed with a pinned RSA-4096 certificate (`mobile/android/release-cert.sha256`), not distributed via Google Play. Verify the `.sha256` file and signer certificate (`apksigner verify --print-certs`) before sideloading; see [`mobile/android/SIGNING.md`](../mobile/android/SIGNING.md).

## Check for updates & upgrade

Magpie-Rust includes a **non-intrusive stable-release update checker** across CLI, Desktop, and Android Companion:

- **Stable releases only:** ignores drafts, prereleases (`-alpha`/`-beta`/`-rc`), and same/older versions.
- **Zero user data uploaded:** sends only a read-only HTTPS `GET` to GitHub's `releases/latest` endpoint with a static `User-Agent` — never sends OS, architecture, version, credentials, or identifiers.
- **Rate-limited, bounded, offline-safe:** automatic checks run at most once every 24 hours, respect HTTP `403`/`429` backoff, use a 3-second timeout, and never block startup or gateway traffic when offline.
- **No silent installation:** never auto-downloads or overwrites binaries; always shows the official release link and explicit upgrade command.
- **CLI pipeline-safe:** automatic CLI notices print only to `stderr` on interactive terminals (`stdout` and `stderr` are TTYs), never on `--json`, `serve`, piped output, `CI=true`, or `MAGPIE_RUST_NO_UPDATE_CHECK=1`.
- **GUI controls:** Desktop and Android show a dismissible banner with **Skip this version**, **Dismiss**, manual **Check for updates**, and an **Auto-check** opt-out toggle.
- **Configuration preserved:** upgrading never overwrites or removes `~/.config/magpie-rust/*` (`magpie.json`, `magpie-rust.env`, `usage-state.json`, `usage.jsonl`) or `.magpie-rust.bak` client backups.

### Manual check & upgrade commands

| Surface | Manual check | Upgrade command / path | Disable automatic checks |
| --- | --- | --- | --- |
| **CLI (Homebrew)** | `magpie-rust update` | `brew update && brew upgrade wnzai/tap/magpie-rust` | `magpie-rust update --auto off` or `MAGPIE_RUST_NO_UPDATE_CHECK=1` |
| **CLI (`install.sh`)** | `magpie-rust update` | `curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh \| sh` | `magpie-rust update --auto off` or `MAGPIE_RUST_NO_UPDATE_CHECK=1` |
| **CLI (Windows `.zip`)** | `magpie-rust.exe update` | Download new `.zip` + `.sha256` from Releases, verify, replace `magpie-rust.exe` | `magpie-rust.exe update --auto off` or `MAGPIE_RUST_NO_UPDATE_CHECK=1` |
| **Desktop (macOS)** | Settings → **Check for updates** (or tray menu) | `curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh \| sh -s -- --desktop` (or download `.dmg`) | Settings → uncheck **Automatically check for stable updates** |
| **Desktop (Windows)** | Settings → **Check for updates** (or tray menu) | Download new `.msi` / `.exe` from Releases, verify `SHA256SUMS.txt`, run installer | Settings → uncheck **Automatically check for stable updates** |
| **Desktop (Linux)** | Settings → **Check for updates** (or tray menu) | Replace `.AppImage` or run `sudo apt install ./magpie-rust-desktop-linux-x64.deb` | Settings → uncheck **Automatically check for stable updates** |
| **Android Companion** | Tap **Check for updates** | Tap **Download** → verify `.sha256` & cert → install over existing release APK (in-place upgrade) | Uncheck **Auto-check stable updates** |
| **Mobile LAN PWA** | Served from host `companion.py` | Upgrade host Magpie-Rust and reload the PWA (Service Worker cache updates automatically) | Offline/LAN-only by design |

### Upgrading from `v0.9.2` or earlier (first-time upgrade)

Versions `v0.9.2` and earlier did not ship the built-in update checker. Perform one manual upgrade using your installation method — your existing configuration (`~/.config/magpie-rust/` and `.magpie-rust.bak` backups) is preserved automatically (and pre-`v0.8.0` configs migrate automatically on first run):

1. **Homebrew (macOS / Linux):** `brew update && brew upgrade wnzai/tap/magpie-rust && magpie-rust --version`
2. **CLI script (macOS / Linux):** `curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh && magpie-rust --version`
3. **macOS Desktop:** quit `Magpie-Rust Desktop.app`, then run `curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh -s -- --desktop` (or download the latest `.dmg` and replace the app in `/Applications`).
4. **Windows Desktop / CLI:** quit `Magpie-Rust Desktop`, download the latest `.msi`/`.exe` (or CLI `.zip`) + `SHA256SUMS.txt`, verify SHA-256, and install over the previous version.
5. **Linux Desktop:** quit `Magpie-Rust Desktop`, verify `SHA256SUMS.txt`, and replace the `.AppImage` or run `sudo apt install ./magpie-rust-desktop-linux-x64.deb`.
6. **Android Companion:** download the latest release-signed `.apk` + `.sha256`, verify checksum and pinned certificate, and install in place over `v0.8.1+` release APKs (if still on an old debug APK, uninstall first per [`mobile/android/SIGNING.md`](../mobile/android/SIGNING.md)).

## Install from source

With stable Rust and Cargo, run from a checkout.

```sh
cargo build --release --locked
./target/release/magpie-rust --version
./target/release/magpie-rust serve --help
```

On Windows, the executable is `target\release\magpie-rust.exe`.

## Run locally

This example assumes a mock upstream listening on port 8080.

```sh
magpie-rust init --upstream http://127.0.0.1:8080
magpie-rust serve
curl --fail http://127.0.0.1:8787/healthz
```

Point the client at `http://127.0.0.1:8787`. For proxy requests the client
supplies any authorization required by the configured upstream.
`GET /healthz` returns HTTP 200 with `ok` when the gateway responds. It
doesn't confirm upstream reachability or authorization.

## Run in a container

Set `MAGPIE_RUST_UPSTREAM` to an HTTP(S) URL
reachable from inside the container. This example uses a reserved placeholder
that you must replace. The health check still works with the placeholder because
it runs locally.

```sh
MAGPIE_RUST_UPSTREAM=http://upstream.example.invalid:8080 docker compose up --build
curl --fail http://127.0.0.1:8787/healthz
```

Compose publishes the gateway on host loopback only. The process listens on
all interfaces inside its container, so peers on the same container network
can reach it. Magpie-Rust has no built-in client authentication or listener TLS.
If exposing it beyond localhost, put authentication and TLS in front of it
and restrict direct access to the container port.

## Build and publish release artifacts

`Release` workflow dispatch builds artifacts without publishing. Pushing a
stable `vMAJOR.MINOR.PATCH` tag that matches `Cargo.toml` runs the release
matrix. Each job runs mock tests, checks the release CLI, and uploads a
versioned archive and its checksum. The macOS desktop job re-signs the `.app`
ad-hoc, builds the DMG, mounts it, and gates on `codesign --verify --deep --strict`.
The publishing job waits for all targets, verifies checksums, creates the GitHub
Release, and updates `wnzai/homebrew-tap` when `HOMEBREW_TAP_TOKEN` is set.

## Host the static site

Publish the contents of `site/` as the hosting root or a subdirectory.
`index.html` is self-contained (inline CSS and SVG) and needs no build step or runtime. The `Pages` workflow deploys `site/` plus `assets/social-preview.png` when GitHub Pages is set to use GitHub Actions. To preview
locally, run `python3 -m http.server --bind 127.0.0.1 --directory site 8000`.
