# Magpie-Rust Companion Android Release Signing & Upgrades

Magpie-Rust Companion (`io.kestrel.companion`, package ID preserved for signing/upgrade continuity) uses an **offline, local-only release signing key**. Private keys and keystore passwords are never committed to Git, logged, or uploaded to GitHub Actions CI.

CI (`mobile.yml`) continues to build ephemeral `magpie-rust-debug.apk` artifacts for automated checks only.

## Official Release Certificate (Public Fingerprint)

Every official release APK must be signed by the same long-term RSA-4096 certificate:

- **Package**: `io.kestrel.companion`
- **Alias**: `kestrel-release`
- **Subject / Issuer**: `CN=Kestrel Android Release, O=wnzai`
- **Algorithm**: `SHA256withRSA` (4096-bit RSA, PKCS12, 10,000-day validity)
- **SHA-256 Digest**: `F9:FE:9C:77:C6:CA:AE:2D:60:45:15:6B:F8:8C:E9:5F:C1:A0:CC:01:67:84:5A:46:8E:8A:BD:81:A7:41:8C:08`
- **SHA-1 Digest**: `27:5E:28:4E:EC:4C:3C:D0:00:66:A3:4D:97:69:96:72:40:38:CC:7B`

The pinned SHA-256 digest is stored in [`release-cert.sha256`](release-cert.sha256) and verified automatically by `build-release.sh`.

Users can independently verify any downloaded APK:

```sh
apksigner verify --verbose --print-certs magpie-rust-android-v0.8.1-vc16-release.apk
shasum -a 256 -c magpie-rust-android-v0.8.1-vc16-release.apk.sha256
```

## Offline Local Build & Sign Workflow

### Prerequisites

- JDK 17+ (`javac`, `keytool`)
- Android SDK 35 (`platforms;android-35` and `build-tools;35.0.0`)
- Local protected keystore at `~/Library/Application Support/wnzai-android-signing/kestrel-release.p12` (`chmod 600` inside `chmod 700` directory)
- macOS Keychain entry: service `io.kestrel.companion.android-release-keystore`, account `kestrel-release` (or on Linux/offline machines, set `MAGPIE_RUST_RELEASE_KS_PASS_FILE` to a `0400` file containing the password)

### Build and Sign

```sh
export JAVA_HOME=/opt/homebrew/opt/openjdk@17
export PATH="$JAVA_HOME/bin:$PATH"
export ANDROID_HOME="$HOME/Library/Android/sdk"
bash mobile/android/build-release.sh
```

Outputs (gitignored under `mobile/android/dist/`):
- `magpie-rust-android-v<versionName>-vc<versionCode>-release.apk`
- `magpie-rust-android-v<versionName>-vc<versionCode>-release.apk.sha256`

## Publishing the APK with a release

The keystore and its password never go to GitHub Actions. After the Release workflow has
created the GitHub Release for a tag, run this on the signing machine:

```sh
export JAVA_HOME=/opt/homebrew/opt/openjdk@17
export PATH="$JAVA_HOME/bin:$PATH"
export ANDROID_HOME="$HOME/Library/Android/sdk"
scripts/release-apk.sh v0.8.1
```

The script checks out the tag into a temporary worktree, runs `build-release.sh` (password
read from the Keychain, never printed or written to disk), verifies the signer against
`release-cert.sha256`, uploads `magpie-rust-android-v<version>-vc<code>-release.apk` and
its `.sha256` with `gh release upload`, then downloads both and re-checks the checksum.

The Release workflow's `android-apk` job waits up to 30 minutes after a tag push for these
two assets, verifies the checksum and the pinned certificate, and fails the release if they
are missing. To re-check after a late upload, run the Release workflow manually with
`tag=v<version>`.

## Version Upgrades

1. Increment `android:versionCode` strictly monotonically in `mobile/android/AndroidManifest.xml` (e.g. `7` -> `8`) and update `android:versionName` to match the release version.
2. Build and sign with the same `kestrel-release.p12` keystore.
3. Verify both fresh installation and in-place upgrade (`adb install -r`) on an isolated emulator before publishing.

## Migration from Debug / Test APKs (`magpie-rust-debug.apk`)

Earlier CI builds used a disposable per-build debug key (`CN=Magpie-Rust Debug`). Android enforces signature continuity per package name, so installing a release-signed APK directly over a debug APK fails with `INSTALL_FAILED_UPDATE_INCOMPATIBLE`.

**One-time migration steps:**
1. Open Magpie-Rust Companion and tap **Revoke pairing** (if currently paired). Note: Magpie-Rust Companion keeps pairing sessions only in memory and sets `android:allowBackup="false"`, so no local user data is lost on uninstall.
2. Uninstall the debug build (`Settings -> Apps -> Magpie-Rust Companion -> Uninstall`, or `adb uninstall io.kestrel.companion`).
3. Install the official release-signed APK and pair again using a fresh QR code from the desktop/CLI gateway.
4. All subsequent release builds signed with the official release key upgrade cleanly in place.

## Keystore Backup & Disaster Recovery

- **Storage**: Keep `kestrel-release.p12` only on the maintainer's encrypted local disk (`chmod 600` inside `chmod 700` directory) and store its passphrase in the OS keychain (`login.keychain-db`).
- **Offline Backup**: Maintain at least two encrypted offline backups (e.g., encrypted USB drive in a secure location + encrypted password manager vault) storing:
  1. `kestrel-release.p12` (verified via `shasum -a 256`)
  2. The keystore passphrase (stored separately from the `.p12` file)
  3. The public certificate fingerprint (`release-cert.sha256`)
- **Restore on a New Maintainer Machine**:
  1. Copy `kestrel-release.p12` into `~/Library/Application Support/wnzai-android-signing/` with `chmod 700` on the directory and `chmod 600` on the file.
  2. Import the passphrase into macOS Keychain under service `io.kestrel.companion.android-release-keystore` and account `kestrel-release` (via `security -i` stdin, never in shell history or CLI arguments).
  3. Run `bash mobile/android/build-release.sh` and confirm `apksigner verify` matches `release-cert.sha256`.
- **If the Private Key Is Permanently Lost or Compromised**:
  - Android cannot perform an in-place signature replacement without the previous private key.
  - Generate a new release key, update `release-cert.sha256`, publish a security/migration advisory with the new public fingerprint, and instruct users to perform a clean uninstall/reinstall (or migrate to a new `package` ID if side-by-side migration is required).
