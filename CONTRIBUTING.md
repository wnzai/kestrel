# Contributing to Magpie-Rust

Start with the [architecture](docs/architecture.md) and
[support matrix](docs/support-matrix.md). For security concerns, follow
[SECURITY.md](SECURITY.md) before opening a public discussion.

## Build and test the gateway

Use stable Rust (minimum 1.88) with rustfmt and Clippy. Run from the
repository root. Keep tests on loopback with mock upstreams and dummy keys.
Never send test requests to a paid API.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
./target/release/magpie-rust --version
```

After fetching dependencies you can add `--offline` to Cargo commands.
For changes to the request path, reproduce the [benchmark](README.md#overhead)
and report hardware, settings and the direct baseline.

## Test Magpie-Rust Desktop without opening a window

Use Node.js 22, npm, the native Tauri 2 build tools for your platform and
Chrome or Chromium. See the [desktop workflow](.github/workflows/desktop.yml)
for Linux packages and the platform-specific bundle targets. The following
commands use a POSIX shell, including Git Bash on Windows. Build the gateway
above first. The target-qualified copy supplies the bundled CLI. Setting
`MAGPIE_RUST_BIN` ensures the integration tests exercise the real executable.

```sh
host=$(rustc -vV | sed -n 's/^host: //p')
ext=""
case "$host" in *windows*) ext=.exe ;; esac
export MAGPIE_RUST_BIN="$(pwd)/target/release/magpie-rust$ext"
test -x "$MAGPIE_RUST_BIN" || exit 1
mkdir -p app/src-tauri/binaries
cp "$MAGPIE_RUST_BIN" "app/src-tauri/binaries/magpie-rust-$host$ext"
cd app
npm ci
npm test
npm run build
npm run screenshots
cd src-tauri
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Set `CHROME` to the browser executable if needed. The screenshot suite uses
mock status data and headless Chrome. Inspect any changes under
`docs/screenshots/` before staging. Keep automated checks headless. Do not
launch the desktop app, open a visible browser or record the screen.
To build installers without starting the app, run `npx tauri build --ci`
from `app/` after setting up the sidecar.

## Release steps

1. Bump the version in `Cargo.toml`, `app/package.json`, `app/package-lock.json`,
   `app/src-tauri/Cargo.toml`, `app/src-tauri/tauri.conf.json`, `scripts/install.sh`,
   the website and the eight READMEs. In `mobile/android/AndroidManifest.xml`, set
   `android:versionName` to the same version and increase `android:versionCode` by one.
   Add `docs/releases/vX.Y.Z.md` and a changelog entry. Refresh `Cargo.lock` files.
2. Merge the release PR after `test`, `windows` and `msrv` pass, then tag `main`:
   `git tag vX.Y.Z && git push origin vX.Y.Z`.
3. Wait for the Release workflow to create the GitHub Release.
4. On the signing machine (keystore and Keychain entry as in
   [SIGNING.md](mobile/android/SIGNING.md)), run `scripts/release-apk.sh vX.Y.Z`.
   It builds the APK from the tag, checks the pinned certificate, uploads the APK and
   its `.sha256`, and verifies the uploaded copy.
5. The Release workflow's `android-apk` job waits up to 30 minutes for the APK and fails
   if it is missing or signed by another key. If you upload later, run the Release
   workflow manually with `tag=vX.Y.Z` to re-check.
6. Confirm the Homebrew tap update (`wnzai/homebrew-tap`) and the Pages deployment.

## Pull request checklist

- [ ] Describe the user-visible change, reproduction and checks run. Include
      a regression test for a fix and identify any untested platforms.
- [ ] Run the relevant commands above and keep manifests and lockfiles in sync.
- [ ] Check that logs, fixtures, screenshots and artifacts contain no private
      data, credentials, personal paths or real prompts.
- [ ] Update the changelog and relevant documentation. Check all eight language
      links, translation keys and placeholders for user-facing changes.
- [ ] For website changes, assemble the files as in the [Pages workflow](.github/workflows/pages.yml).
      Check narrow and desktop widths in both themes with headless Chrome.
      Verify image loading, language selection and keyboard navigation.
- [ ] Keep generated build output and temporary test captures out of the PR.
