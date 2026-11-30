#!/bin/sh
# Install the `retrodoc` binary a GitHub release published for this platform, checked against its SHA-256
# (spec `specs/install.md`, ADR 0059):
#
#   curl -fsSL https://raw.githubusercontent.com/Electron-libre/RetroDoc/main/install.sh | sh
#
# RETRODOC_VERSION       a release tag (`v0.15.0`) instead of the latest release
# RETRODOC_INSTALL_DIR   where to put `retrodoc` (default `~/.local/bin`)
# RETRODOC_RELEASE_URL   the base of the release downloads (default the releases of the GitHub repository)
set -eu

repo=https://github.com/Electron-libre/RetroDoc
base=${RETRODOC_RELEASE_URL:-$repo/releases}
version=${RETRODOC_VERSION:-}
dir=${RETRODOC_INSTALL_DIR:-$HOME/.local/bin}

fail() {
  echo "retrodoc install: $*" >&2
  exit 1
}

os=$(uname -s)
arch=$(uname -m)
case "$os-$arch" in
  Linux-x86_64) target=x86_64-unknown-linux-musl ;;
  Linux-aarch64 | Linux-arm64) target=aarch64-unknown-linux-musl ;;
  Darwin-arm64) target=aarch64-apple-darwin ;;
  *) fail "no prebuilt binary for $os $arch; build it from source: $repo#install" ;;
esac

command -v curl >/dev/null 2>&1 || fail "curl is needed to download the release: install it and run again"

asset=retrodoc-$target.tar.gz
if [ -n "$version" ]; then
  url=$base/download/$version/$asset
else
  url=$base/latest/download/$asset
fi

tmp=$(mktemp -d)
partial=
trap 'rm -rf "$tmp" ${partial:+"$partial"}' EXIT
trap 'exit 130' INT TERM

fetch() {
  curl -fsSL -o "$2" "$1" || fail "could not fetch $1"
}
fetch "$url" "$tmp/$asset"
fetch "$url.sha256" "$tmp/$asset.sha256"

if command -v sha256sum >/dev/null 2>&1; then
  actual=$(sha256sum "$tmp/$asset" | cut -d ' ' -f 1)
elif command -v shasum >/dev/null 2>&1; then
  actual=$(shasum -a 256 "$tmp/$asset" | cut -d ' ' -f 1)
else
  fail "neither sha256sum nor shasum is installed: cannot check $asset"
fi
expected=$(cut -d ' ' -f 1 "$tmp/$asset.sha256")
[ "$expected" = "$actual" ] \
  || fail "$asset does not match its published SHA-256 (published $expected, downloaded $actual): not installed"

top=retrodoc-$target
tar -xzf "$tmp/$asset" -C "$tmp" "$top/retrodoc" || fail "$asset holds no $top/retrodoc"

mkdir -p "$dir"
# Copied next to the target then renamed, so a failed copy leaves the installed binary as it was.
partial="$dir/.retrodoc.partial"
cp "$tmp/$top/retrodoc" "$partial"
chmod 755 "$partial"
mv -f "$partial" "$dir/retrodoc"
partial=

echo "installed $dir/retrodoc: $("$dir/retrodoc" --version)"
case ":$PATH:" in
  *":$dir:"*) ;;
  *) echo "$dir is not on your PATH; add it, e.g. export PATH=\"$dir:\$PATH\"" ;;
esac
