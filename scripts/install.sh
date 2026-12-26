#!/bin/sh
set -eu

usage() {
    printf '%s\n' 'Usage: install.sh [--desktop] [vMAJOR.MINOR.PATCH]' \
        'Installs magpie-rust CLI to ~/.local/bin (default).' \
        'With --desktop (macOS arm64): downloads the DMG via curl (no browser quarantine),' \
        'verifies SHA-256 against SHA256SUMS.txt, and installs Magpie-Rust Desktop.app' \
        'to /Applications (or ~/Applications if /Applications is not writable).' \
        'Set MAGPIE_INSTALL_DIR for CLI, or MAGPIE_APP_DIR for --desktop.'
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
    Darwin:x86_64) platform=macos-x86_64; target=x86_64-apple-darwin ;;
    *) fail "prebuilt installer supports Linux x86_64 and macOS arm64 or x86_64. See docs/support-matrix.md." ;;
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
    *[!v0-9.]*) fail "expected a stable release tag such as v0.12.5" ;;
esac
printf '%s\n' "$tag" | LC_ALL=C grep -Exq 'v[0-9]+\.[0-9]+\.[0-9]+' ||
    fail "expected a stable release tag such as v0.12.5"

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
    printf 'Installed %s/Magpie-Rust Desktop.app (%s) — verified SHA-256; existing config in ~/.config/magpie-rust preserved.\n' "$app_dir" "$tag"
    exit 0
fi

case "$tag" in
    v0.2.0|v0.3.0|v0.4.0|v0.4.1|v0.5.0|v0.5.1|v0.6.0) archive=$platform.tar.gz ;;
    *) archive=magpie-rust-$platform.tar.gz ;;
esac
destination=${MAGPIE_INSTALL_DIR:-"$HOME/.local/bin"}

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
printf '%s\n' "$entries" | grep -Fxq 'magpie-rust' ||
    fail "archive does not contain magpie-rust executable"

tar -xOzf "$work_dir/$archive" magpie-rust > "$work_dir/magpie-rust"
install_bin "$work_dir/magpie-rust" magpie-rust
printf 'Installed %s/magpie-rust (%s)\n' "$destination" "$tag"

shell_rc() {
    os_name=${MAGPIE_INSTALL_OS:-$(uname -s)}
    case "${SHELL-}" in
        */zsh)
            if [ "$os_name" = "Darwin" ]; then
                printf '%s\n' '~/.zprofile'
            else
                printf '%s\n' '~/.zshrc'
            fi
            ;;
        */bash)
            if [ "$os_name" = "Darwin" ]; then
                printf '%s\n' '~/.bash_profile'
            else
                printf '%s\n' '~/.bashrc'
            fi
            ;;
        */fish)
            printf '%s\n' '~/.config/fish/config.fish'
            ;;
        *)
            if [ "$os_name" = "Darwin" ]; then
                printf '%s\n' '~/.zprofile'
            else
                printf '%s\n' '~/.profile'
            fi
            ;;
    esac
}

case ":${PATH-}:" in
    *":$destination:"*) ;;
    *)
        rc=$(shell_rc)
        if [ "$rc" = '~/.config/fish/config.fish' ]; then
            printf '%s is not on your PATH. Add it, for example:\n  fish_add_path %s\n' \
                "$destination" "$destination"
        else
            printf '%s is not on your PATH. Add it, for example:\n  echo '\''export PATH="%s:$PATH"'\'' >> %s && export PATH="%s:$PATH"\n' \
                "$destination" "$destination" "$rc" "$destination"
        fi
        ;;
esac
printf 'Next: magpie-rust setup\nSee `magpie-rust --help` for routing, privacy, pricing, and quota commands.\n'
