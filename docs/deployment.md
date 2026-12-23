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
`.sha256` file before installing to `~/.local/bin/magpie-rust` (plus the legacy
`kestrel` compatibility alias). Set `MAGPIE_INSTALL_DIR` (legacy:
`KESTREL_INSTALL_DIR`) to change the destination.

### macOS Desktop DMG (no quarantine or browser download)

To install `Magpie-Rust Desktop.app` on macOS arm64 **without browser quarantine** (double-click to open immediately, no warning or right-click needed):

```sh
curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/main/scripts/install.sh | sh -s -- --desktop
```

The `.dmg` is ad-hoc signed (`codesign --verify --deep --strict` passes), not Apple-notarized. If you downloaded it in a browser instead, after dragging `Magpie-Rust Desktop.app` to `/Applications`:

- **Option 1 (Finder):** Right-click `Magpie-Rust Desktop.app` → **Open** → confirm **Open**.
- **Option 2 (Terminal):** Remove the browser quarantine attribute:

```sh
xattr -dr com.apple.quarantine "/Applications/Magpie-Rust Desktop.app"
```

### Windows x86_64

Download the versioned ZIP and its `.sha256` file from the same release. In
PowerShell, run `Get-FileHash -Algorithm SHA256 .\<archive>.zip` with the
downloaded filename. Compare its hash with the first field in the checksum file
before extracting with `Expand-Archive` and running `.\magpie-rust.exe --version`.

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

Set `MAGPIE_RUST_UPSTREAM` (legacy: `KESTREL_UPSTREAM`) to an HTTP(S) URL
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
