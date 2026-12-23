#!/usr/bin/env bash
# Offline local release build & signing for Kestrel Companion (io.kestrel.companion).
# Requires JDK 17+, Android SDK 35 (build-tools;35.0.0, platforms;android-35),
# and the local release keystore (never committed to git or uploaded to CI).
set -euo pipefail

cd "$(dirname "$0")"

ANDROID_HOME="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
tools="$ANDROID_HOME/build-tools/35.0.0"
api="$ANDROID_HOME/platforms/android-35/android.jar"

if [[ ! -x "$tools/apksigner" || ! -f "$api" ]]; then
  echo "error: Android SDK 35 (platforms;android-35 and build-tools;35.0.0) not found under $ANDROID_HOME" >&2
  exit 1
fi

KEYSTORE="${KESTREL_RELEASE_KEYSTORE:-$HOME/Library/Application Support/wnzai-android-signing/kestrel-release.p12}"
KEY_ALIAS="${KESTREL_RELEASE_KEY_ALIAS:-kestrel-release}"
KEYCHAIN_SERVICE="${KESTREL_KEYCHAIN_SERVICE:-io.kestrel.companion.android-release-keystore}"
OUT_DIR="${KESTREL_ANDROID_OUT_DIR:-dist}"

if [[ ! -f "$KEYSTORE" ]]; then
  echo "error: release keystore not found at: $KEYSTORE" >&2
  echo "Set KESTREL_RELEASE_KEYSTORE to the protected local PKCS12 keystore path." >&2
  exit 1
fi

version_code=$(sed -n 's/.*android:versionCode="\([0-9][0-9]*\)".*/\1/p' AndroidManifest.xml | head -n 1)
version_name=$(sed -n 's/.*android:versionName="\([^"]*\)".*/\1/p' AndroidManifest.xml | head -n 1)
if [[ -z "$version_code" || -z "$version_name" ]]; then
  echo "error: could not parse versionCode/versionName from AndroidManifest.xml" >&2
  exit 1
fi

expected_cert=$(tr -d '[:space:]' < release-cert.sha256 | tr '[:upper:]' '[:lower:]')
if [[ ! "$expected_cert" =~ ^[0-9a-f]{64}$ ]]; then
  echo "error: invalid pinned certificate digest in release-cert.sha256" >&2
  exit 1
fi

work=$(mktemp -d)
cleanup() {
  unset KESTREL_KS_PASS 2>/dev/null || true
  rm -rf "$work"
}
trap cleanup EXIT

javac --release 8 -classpath "$api" -d "$work" Main.java
"$tools/d8" --lib "$api" --min-api 26 --output "$work" "$work"/io/kestrel/companion/*.class
"$tools/aapt" package -f -M AndroidManifest.xml -S res -I "$api" -F "$work/base.apk"
(cd "$work" && zip -q base.apk classes.dex)
"$tools/zipalign" -f 4 "$work/base.apk" "$work/aligned.apk"

mkdir -p "$OUT_DIR"
apk="$OUT_DIR/magpie-rust-android-v${version_name}-vc${version_code}-release.apk"

sign_args=(
  sign
  --ks "$KEYSTORE"
  --ks-key-alias "$KEY_ALIAS"
  --v1-signing-enabled true
  --v2-signing-enabled true
  --v3-signing-enabled true
  --out "$apk"
)

if [[ -n "${KESTREL_RELEASE_KS_PASS_FILE:-}" ]]; then
  if [[ ! -r "$KESTREL_RELEASE_KS_PASS_FILE" ]]; then
    echo "error: KESTREL_RELEASE_KS_PASS_FILE is not readable" >&2
    exit 1
  fi
  sign_args+=(--ks-pass "file:$KESTREL_RELEASE_KS_PASS_FILE")
elif [[ "$(uname -s)" == "Darwin" ]]; then
  KESTREL_KS_PASS=$(/usr/bin/security find-generic-password -a "$KEY_ALIAS" -s "$KEYCHAIN_SERVICE" -w)
  export KESTREL_KS_PASS
  sign_args+=(--ks-pass "env:KESTREL_KS_PASS")
else
  echo "error: set KESTREL_RELEASE_KS_PASS_FILE on non-macOS systems" >&2
  exit 1
fi

"$tools/apksigner" "${sign_args[@]}" "$work/aligned.apk"
unset KESTREL_KS_PASS

verify_out=$("$tools/apksigner" verify --verbose --print-certs "$apk")
printf '%s\n' "$verify_out"

actual_cert=$(printf '%s\n' "$verify_out" | sed -n 's/.*Signer #1 certificate SHA-256 digest: \([0-9a-fA-F]\{64\}\).*/\1/p' | head -n 1 | tr '[:upper:]' '[:lower:]')
if [[ "$actual_cert" != "$expected_cert" ]]; then
  echo "error: signing certificate SHA-256 mismatch!" >&2
  echo "  expected: $expected_cert" >&2
  echo "  actual:   ${actual_cert:-<none>}" >&2
  rm -f "$apk"
  exit 1
fi

badging=$("$tools/aapt" dump badging "$apk")
printf '%s\n' "$badging" | grep -F "package: name='io.kestrel.companion' versionCode='${version_code}' versionName='${version_name}'" >/dev/null
printf '%s\n' "$badging" | grep -F "launchable-activity: name='io.kestrel.companion.Main'" >/dev/null
unzip -t "$apk" classes.dex >/dev/null

if command -v sha256sum >/dev/null 2>&1; then
  (cd "$OUT_DIR" && sha256sum "$(basename "$apk")" > "$(basename "$apk").sha256")
else
  (cd "$OUT_DIR" && shasum -a 256 "$(basename "$apk")" > "$(basename "$apk").sha256")
fi

echo "Release APK ready: $apk"
cat "${apk}.sha256"
