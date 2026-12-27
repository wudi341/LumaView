#!/usr/bin/env bash
# Run from a built checkout. Creates an archive only, never installs it.
set -euo pipefail
unset GH_TOKEN GITHUB_TOKEN GH_ENTERPRISE_TOKEN GITHUB_ENTERPRISE_TOKEN GIT_ASKPASS
unset ACTIONS_RUNTIME_TOKEN ACTIONS_ID_TOKEN_REQUEST_TOKEN CARGO_REGISTRY_TOKEN
cd "$(dirname "$0")/.."
version=$(awk -F'"' '/^version = / {print $2;exit}' Cargo.toml)
test "$(uname -m)" = x86_64
test -x target/release/lumaview
test -s target/THIRD-PARTY-NOTICES.txt
python3 scripts/check_build.py target/release/lumaview
desktop=io.github.wudi341.LumaView
desktop-file-validate "packaging/linux/$desktop.desktop"
mkdir -p dist
staging=$(mktemp -d target/linux.XXXXXX)
trap 'rm -rf -- "$staging"' EXIT
name="LumaView-$version-linux-x86_64"
root="$staging/$name"
install -Dm755 target/release/lumaview "$root/bin/lumaview"
# Keep the original Release executable available for local diagnosis.
strip --strip-unneeded "$root/bin/lumaview"
wc -c target/release/lumaview "$root/bin/lumaview"
install -Dm644 "packaging/linux/$desktop.desktop" "$root/share/applications/$desktop.desktop"
install -Dm644 assets/lumaview.svg "$root/share/icons/hicolor/scalable/apps/$desktop.svg"
install -m644 LICENSE THIRD_PARTY.md target/THIRD-PARTY-NOTICES.txt target/RUST-COPYRIGHT.html "$root/"
install -m644 QUICKSTART.md "$root/README.md"
"$root/bin/lumaview" --version | grep -F "LumaView $version"
# Make the archive independent of staging times, directory enumeration,
# the packager's identity and local umask. Keep the executable bits.
epoch=${SOURCE_DATE_EPOCH:-0}
if [[ ! "$epoch" =~ ^[0-9]+$ ]]; then
    echo 'SOURCE_DATE_EPOCH must be a non-negative integer.' >&2
    exit 1
fi
LC_ALL=C tar --format=gnu --sort=name --mtime="@$epoch" \
    --owner=0 --group=0 --numeric-owner --mode='u+rwX,go+rX,go-w' \
    -C "$staging" -cf - "$name" | gzip -n > "$staging/package.tar.gz"
tar -tzf "$staging/package.tar.gz"
mv "$staging/package.tar.gz" "dist/$name.tar.gz"
(cd dist && sha256sum "$name.tar.gz" > "$name.tar.gz.sha256")
