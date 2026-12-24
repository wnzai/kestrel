#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
tools="$ANDROID_HOME/build-tools/35.0.0"
api="$ANDROID_HOME/platforms/android-35/android.jar"
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
javac --release 8 -classpath "$api" -d "$out" UpdatePolicy.java Main.java
"$tools/d8" --lib "$api" --min-api 26 --output "$out" "$out"/io/kestrel/companion/*.class
"$tools/aapt" package -f -M AndroidManifest.xml -S res -I "$api" -F "$out/base.apk"
(cd "$out" && zip -q base.apk classes.dex)
"$tools/zipalign" -f 4 "$out/base.apk" "$out/aligned.apk"
keytool -genkeypair -keystore "$out/debug.jks" -storepass android -keypass android -alias debug -keyalg RSA -validity 365 -dname "CN=Magpie-Rust Debug"
"$tools/apksigner" sign --ks "$out/debug.jks" --ks-pass pass:android --out magpie-rust-debug.apk "$out/aligned.apk"
"$tools/apksigner" verify --verbose magpie-rust-debug.apk
"$tools/aapt" dump badging magpie-rust-debug.apk | grep "^launchable-activity: name='io.kestrel.companion.Main'"
unzip -t magpie-rust-debug.apk classes.dex
