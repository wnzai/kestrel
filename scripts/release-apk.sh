#!/usr/bin/env bash
# Builds, signs, verifies and uploads the Magpie-Rust Companion release APK to a GitHub Release.
#
#   scripts/release-apk.sh v0.8.1
#
# The release keystore never leaves this machine: mobile/android/build-release.sh reads the
# keystore password from the macOS Keychain (or MAGPIE_RUST_RELEASE_KS_PASS_FILE) and passes
# it to apksigner via an environment variable. Nothing here prints or writes the password.
# Needs: JDK 17+, Android SDK 35, gh (authenticated with write access to wnzai/magpie-rust).
set -euo pipefail

tag=${1:-}
[[ "$tag" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "usage: $0 vX.Y.Z" >&2; exit 2; }
root=$(cd "$(dirname "$0")/.." && pwd)
repo=${MAGPIE_RUST_REPO:-wnzai/magpie-rust}

if [[ -z "${JAVA_HOME:-}" && -d /opt/homebrew/opt/openjdk@17 ]]; then
  export JAVA_HOME=/opt/homebrew/opt/openjdk@17
  export PATH="$JAVA_HOME/bin:$PATH"
fi
export ANDROID_HOME="${ANDROID_HOME:-$HOME/Library/Android/sdk}"

# Build from the exact tagged sources, not from the working tree.
work=$(mktemp -d)
cleanup() { git -C "$root" worktree remove --force "$work/src" >/dev/null 2>&1 || true; rm -rf "$work"; }
trap cleanup EXIT
git -C "$root" fetch --quiet origin "refs/tags/$tag:refs/tags/$tag" 2>/dev/null || true
git -C "$root" worktree add --quiet --detach "$work/src" "$tag"

version_name=$(sed -n 's/.*android:versionName="\([^"]*\)".*/\1/p' "$work/src/mobile/android/AndroidManifest.xml" | head -n 1)
version_code=$(sed -n 's/.*android:versionCode="\([0-9][0-9]*\)".*/\1/p' "$work/src/mobile/android/AndroidManifest.xml" | head -n 1)
if [[ "v$version_name" != "$tag" ]]; then
  echo "error: $tag has android:versionName=\"$version_name\"; bump AndroidManifest.xml before tagging" >&2
  exit 1
fi

gh release view "$tag" --repo "$repo" >/dev/null || { echo "error: release $tag does not exist yet; wait for the Release workflow" >&2; exit 1; }

# build-release.sh checks the signer certificate against release-cert.sha256 and the package badging.
MAGPIE_RUST_ANDROID_OUT_DIR="$work/dist" bash "$work/src/mobile/android/build-release.sh"

apk="magpie-rust-android-$tag-vc$version_code-release.apk"
[[ -s "$work/dist/$apk" && -s "$work/dist/$apk.sha256" ]] || { echo "error: expected $apk and $apk.sha256" >&2; exit 1; }
(cd "$work/dist" && shasum -a 256 -c "$apk.sha256")

gh release upload "$tag" "$work/dist/$apk" "$work/dist/$apk.sha256" --repo "$repo" --clobber

# Round trip: download what GitHub now serves and verify checksum + pinned signer.
mkdir "$work/check"
gh release download "$tag" --repo "$repo" --dir "$work/check" --pattern "$apk" --pattern "$apk.sha256"
(cd "$work/check" && shasum -a 256 -c "$apk.sha256")
signer="$ANDROID_HOME/build-tools/35.0.0/apksigner"
actual=$("$signer" verify --print-certs "$work/check/$apk" | sed -n 's/.*Signer #1 certificate SHA-256 digest: \([0-9a-fA-F]\{64\}\).*/\1/p' | head -n 1 | tr 'A-F' 'a-f')
expected=$(tr -d '[:space:]' < "$work/src/mobile/android/release-cert.sha256" | tr 'A-F' 'a-f')
[[ "$actual" == "$expected" ]] || { echo "error: downloaded APK signer mismatch ($actual != $expected)" >&2; exit 1; }
echo "Uploaded and verified $apk on $repo $tag (signer $actual)"

# Trigger Pages re-evaluation on main so a deferred website deploy publishes now that all assets (including APK) are live.
if gh workflow run pages.yml --repo "$repo" --ref main >/dev/null 2>&1; then
  echo "Dispatched Pages workflow on main to publish site if release assets are now complete"
else
  echo "Note: could not dispatch pages.yml automatically (workflow_run on Release completion will still publish Pages)"
fi
