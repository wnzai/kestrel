#!/bin/sh
set -eu

usage() {
    printf '%s\n' 'Usage: install.sh [vMAJOR.MINOR.PATCH]' \
        'Installs magpie-rust (and the backward-compatible kestrel binary) to ~/.local/bin.' \
        'Set MAGPIE_INSTALL_DIR or KESTREL_INSTALL_DIR to override the destination.'
}

fail() {
    printf 'magpie-rust install: %s\n' "$*" >&2
    exit 1
}

case "${1-}" in
    --help|-h) usage; exit 0 ;;
esac
[ "$#" -le 1 ] || fail "expected at most one release tag"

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

releases=https://github.com/wnzai/magpie-rust/releases
if [ "$#" -eq 1 ]; then
    tag=$1
else
    latest=$(download --output /dev/null --write-out '%{url_effective}' "$releases/latest") ||
        fail "could not resolve the latest release. Build from source with cargo build --release --locked."
    case "$latest" in
        "$releases/tag/"*) tag=${latest#"$releases/tag/"} ;;
        *) fail "no latest release found. Build from source with cargo build --release --locked." ;;
    esac
fi
case "$tag" in
    *[!v0-9.]*) fail "expected a stable release tag such as v0.1.0" ;;
esac
printf '%s\n' "$tag" | LC_ALL=C grep -Exq 'v[0-9]+\.[0-9]+\.[0-9]+' ||
    fail "expected a stable release tag such as v0.1.0"

case "$tag" in
    v0.1.0|v0.1.1) archive=kestrel-$tag-$target.tar.gz ;;
    v0.2.0|v0.3.0|v0.4.0|v0.4.1|v0.5.0|v0.5.1|v0.6.0) archive=$platform.tar.gz ;;
    *) archive=magpie-rust-$platform.tar.gz ;;
esac
destination=${MAGPIE_INSTALL_DIR:-${KESTREL_INSTALL_DIR:-"$HOME/.local/bin"}}
work_dir=$(mktemp -d)
pending=
cleanup() {
    [ -z "$pending" ] || rm -f -- "$pending"
    rm -rf -- "$work_dir"
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM

download --output "$work_dir/$archive" "$releases/download/$tag/$archive"
download --output "$work_dir/$archive.sha256" "$releases/download/$tag/$archive.sha256"
if command -v sha256sum >/dev/null 2>&1; then
    hash=$(sha256sum < "$work_dir/$archive")
elif command -v shasum >/dev/null 2>&1; then
    hash=$(shasum -a 256 < "$work_dir/$archive")
else
    fail "sha256sum or shasum is required"
fi
[ "$(cat "$work_dir/$archive.sha256")" = "${hash%% *}  $archive" ] ||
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
    printf 'Installed %s/magpie-rust (and %s/kestrel) (%s)\n' "$destination" "$destination" "$tag"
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
printf 'Next: magpie-rust provider add <name> ... (or kestrel init --upstream <URL>), then magpie-rust up. See magpie-rust --help.\n'
