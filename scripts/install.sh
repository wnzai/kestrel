#!/bin/sh
set -eu

usage() {
    printf '%s\n' 'Usage: install.sh [--desktop] [vMAJOR.MINOR.PATCH]' \
        'Installs magpie-rust CLI to ~/.local/bin (default).' \
        'With --desktop (macOS arm64): downloads the DMG via curl (no browser quarantine),' \
        'verifies SHA-256 against SHA256SUMS.txt, and installs Magpie-Rust Desktop.app' \
        'to /Applications (or ~/Applications if /Applications is not writable).' \
        'Set MAGPIE_INSTALL_DIR (or legacy KESTREL_INSTALL_DIR) for CLI, or MAGPIE_APP_DIR for --desktop.'
}

fail() {
    printf 'magpie-rust install: %s\n' "$*" >&2
    exit 1
}

desktop=0
tag=
for arg in "$@"; do
    case "$arg" in
        --help|-h) usage; exit 0 ;;
        --desktop) desktop=1 ;;
        -*) fail "unknown option: $arg" ;;
        *)
            [ -z "$tag" ] || fail "expected at most one release tag"
            tag=$arg
            ;;
    esac
done

case "$(uname -s):$(uname -m)" in
    Linux:x86_64) platform=linux-x86_64; target=x86_64-unknown-linux-gnu ;;
    Darwin:arm64) platform=macos-arm64; target=aarch64-apple-darwin ;;
    *) fail "prebuilt installer supports Linux x86_64 and macOS arm64. See docs/support-matrix.md." ;;
esac

download() {
    # Ignore curl config files. Use only HTTPS for the request and its redirects.
    curl -q --fail --silent --show-error --location \
        --proto '=https' --proto-redir '=https' "$@"
}

sha256_file() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum < "$1" | awk '{print $1}'
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 < "$1" | awk '{print $1}'
    else
        fail "sha256sum or shasum is required"
    fi
}

releases=https://github.com/wnzai/magpie-rust/releases
if [ -z "$tag" ]; then
    latest=$(download --output /dev/null --write-out '%{url_effective}' "$releases/latest") ||
        fail "could not resolve the latest release. Build from source with cargo build --release --locked."
    case "$latest" in
        "$releases/tag/"*) tag=${latest#"$releases/tag/"} ;;
        *) fail "no latest release found. Build from source with cargo build --release --locked." ;;
    esac
fi
case "$tag" in
    *[!v0-9.]*) fail "expected a stable release tag such as v0.7.2" ;;
esac
printf '%s\n' "$tag" | LC_ALL=C grep -Exq 'v[0-9]+\.[0-9]+\.[0-9]+' ||
    fail "expected a stable release tag such as v0.7.2"

work_dir=$(mktemp -d)
pending=
mount_point=
cleanup() {
    if [ -n "$mount_point" ]; then
        hdiutil detach "$mount_point" >/dev/null 2>&1 || true
    fi
    [ -z "$pending" ] || rm -f -- "$pending"
    rm -rf -- "$work_dir"
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM

if [ "$desktop" -eq 1 ]; then
    [ "$platform" = "macos-arm64" ] || fail "--desktop currently supports macOS arm64 only. See Releases for Windows/Linux installers."
    dmg=magpie-rust-desktop-macos-arm64.dmg
    download --output "$work_dir/$dmg" "$releases/download/$tag/$dmg"
    download --output "$work_dir/SHA256SUMS.txt" "$releases/download/$tag/SHA256SUMS.txt"
    expected=$(awk -v f="$dmg" '$2 == f || $2 == ("*" f) { print $1; exit }' "$work_dir/SHA256SUMS.txt")
    [ -n "$expected" ] || fail "could not find $dmg in SHA256SUMS.txt"
    actual=$(sha256_file "$work_dir/$dmg")
    [ "$expected" = "$actual" ] || fail "checksum mismatch for $dmg"

    mount_point="$work_dir/mnt"
    mkdir -p -- "$mount_point"
    hdiutil attach -nobrowse -readonly -mountpoint "$mount_point" "$work_dir/$dmg" >/dev/null
    app_src="$mount_point/Magpie-Rust Desktop.app"
    [ -d "$app_src" ] || fail "Magpie-Rust Desktop.app not found inside $dmg"

    if [ -n "${MAGPIE_APP_DIR:-}" ]; then
        app_dir=$MAGPIE_APP_DIR
    elif [ -w /Applications ]; then
        app_dir=/Applications
    else
        app_dir="$HOME/Applications"
    fi
    mkdir -p -- "$app_dir"
    stage_app="$work_dir/Magpie-Rust Desktop.app"
    ditto "$app_src" "$stage_app"
    hdiutil detach "$mount_point" >/dev/null 2>&1 || true
    mount_point=

    rm -rf -- "$app_dir/Magpie-Rust Desktop.app"
    mv -- "$stage_app" "$app_dir/Magpie-Rust Desktop.app"
    xattr -dr com.apple.quarantine "$app_dir/Magpie-Rust Desktop.app" >/dev/null 2>&1 || true
    printf 'Installed %s/Magpie-Rust Desktop.app (%s) — no browser quarantine; double-click to open.\n' "$app_dir" "$tag"
    exit 0
fi

case "$tag" in
    v0.1.0|v0.1.1) archive=kestrel-$tag-$target.tar.gz ;;
    v0.2.0|v0.3.0|v0.4.0|v0.4.1|v0.5.0|v0.5.1|v0.6.0) archive=$platform.tar.gz ;;
    *) archive=magpie-rust-$platform.tar.gz ;;
esac
destination=${MAGPIE_INSTALL_DIR:-${KESTREL_INSTALL_DIR:-"$HOME/.local/bin"}}

download --output "$work_dir/$archive" "$releases/download/$tag/$archive"
download --output "$work_dir/$archive.sha256" "$releases/download/$tag/$archive.sha256"
hash=$(sha256_file "$work_dir/$archive")
[ "$(cat "$work_dir/$archive.sha256")" = "$hash  $archive" ] ||
    fail "checksum mismatch for $archive"

install_bin() {
    src=$1
    name=$2
    [ -s "$src" ] || fail "archive contains an empty executable for $name"
    [ ! -d "$destination/$name" ] || fail "$destination/$name is a directory"
    pending=$(mktemp "$destination/.${name}.XXXXXXXX")
    install -m 755 -- "$src" "$pending"
    mv -f -- "$pending" "$destination/$name"
    pending=
}

mkdir -p -- "$destination"
entries=$(tar -tzf "$work_dir/$archive")
has_magpie=0
has_kestrel=0
printf '%s\n' "$entries" | grep -Fxq 'magpie-rust' && has_magpie=1
printf '%s\n' "$entries" | grep -Fxq 'kestrel' && has_kestrel=1

if [ "$has_magpie" -eq 1 ]; then
    tar -xOzf "$work_dir/$archive" magpie-rust > "$work_dir/magpie-rust"
    install_bin "$work_dir/magpie-rust" magpie-rust
    if [ "$has_kestrel" -eq 1 ]; then
        tar -xOzf "$work_dir/$archive" kestrel > "$work_dir/kestrel"
        install_bin "$work_dir/kestrel" kestrel
    fi
    printf 'Installed %s/magpie-rust (%s)\n' "$destination" "$tag"
elif [ "$has_kestrel" -eq 1 ]; then
    # Backward compatibility with <= v0.6.0 archives that only contain kestrel.
    tar -xOzf "$work_dir/$archive" kestrel > "$work_dir/kestrel"
    install_bin "$work_dir/kestrel" kestrel
    install_bin "$work_dir/kestrel" magpie-rust
    printf 'Installed %s/magpie-rust and %s/kestrel (%s)\n' "$destination" "$destination" "$tag"
else
    fail "archive does not contain magpie-rust or kestrel executable"
fi

case ":${PATH-}:" in
    *":$destination:"*) ;;
    *) printf '%s is not on your PATH. Add it, for example:\n  echo '\''export PATH="%s:$PATH"'\'' >> ~/.profile && export PATH="%s:$PATH"\n' \
        "$destination" "$destination" "$destination" ;;
esac
printf 'Next: magpie-rust provider add deepseek --api-key-env DEEPSEEK_API_KEY && magpie-rust claude deepseek/deepseek-chat && magpie-rust up\nSee `magpie-rust --help` (or `magpie-rust init --upstream <URL>` for single-upstream mode).\n'
