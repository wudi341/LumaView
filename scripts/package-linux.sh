#!/usr/bin/env bash
# Run from a built checkout. Creates an archive only, never installs it.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(awk -F'"' '/^version = / {print $2;exit}' Cargo.toml)
test "$(uname -m)" = x86_64
test -x target/release/lumaview
test -s target/THIRD-PARTY-NOTICES.txt
desktop=io.github.wudi341.LumaView
desktop-file-validate "packaging/linux/$desktop.desktop"
mkdir -p dist
staging=$(mktemp -d target/linux.XXXXXX)
name="LumaView-$version-linux-x86_64"
root="$staging/$name"
install -Dm755 target/release/lumaview "$root/bin/lumaview"
# Keep the original Release executable available for local diagnosis.
strip --strip-unneeded "$root/bin/lumaview"
wc -c target/release/lumaview "$root/bin/lumaview"
install -Dm644 "packaging/linux/$desktop.desktop" "$root/share/applications/$desktop.desktop"
install -Dm644 assets/lumaview.svg "$root/share/icons/hicolor/scalable/apps/$desktop.svg"
install -m644 README.md TESTING.md CHANGELOG.md ARCHITECTURE.md ROADMAP.md target/THIRD-PARTY-NOTICES.txt "$root/"
install -Dm644 packaging/README.md "$root/packaging/README.md"
install -Dm644 tests/fixtures/README.md "$root/tests/fixtures/README.md"
cp -R docs "$root/"
"$root/bin/lumaview" --version | grep -F "LumaView $version"
tar -C "$staging" -czf "dist/$name.tar.gz" "$name"
tar -tzf "dist/$name.tar.gz"
(cd dist && sha256sum "$name.tar.gz" > "$name.tar.gz.sha256")
