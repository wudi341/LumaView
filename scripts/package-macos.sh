#!/usr/bin/env bash
# A local ad hoc signature satisfies the arm64 loader. No developer identity,
# hardened runtime, notarization, account access or distribution service.
set -euo pipefail
unset GH_TOKEN GITHUB_TOKEN GH_ENTERPRISE_TOKEN GITHUB_ENTERPRISE_TOKEN GIT_ASKPASS
unset ACTIONS_RUNTIME_TOKEN ACTIONS_ID_TOKEN_REQUEST_TOKEN CARGO_REGISTRY_TOKEN
cd "$(dirname "$0")/.."
test "$(uname -m)" = arm64
python3 scripts/check_build.py target/release/lumaview
version=$(awk -F'"' '/^version = / {print $2;exit}' Cargo.toml)
name="LumaView-$version-macos-arm64"
mkdir -p dist
staging=$(mktemp -d target/macos.XXXXXX)
trap 'rm -rf -- "$staging"' EXIT
bundle="$staging/disk/LumaView.app"
icons="$staging/LumaView.iconset"
mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources" "$icons"
install -m755 target/release/lumaview "$bundle/Contents/MacOS/LumaView"
# Remove local symbols from the copy before signing the assembled bundle.
xcrun strip -x "$bundle/Contents/MacOS/LumaView"
wc -c target/release/lumaview "$bundle/Contents/MacOS/LumaView"
test "$(lipo -archs "$bundle/Contents/MacOS/LumaView")" = arm64
short_version=${version%%-*}
build_version=${version/-beta./b}
[[ "$build_version" =~ ^[0-9]+\.[0-9]+\.[0-9]+(b[1-9][0-9]{0,2})?$ ]]
sed -e "s/@VERSION@/$version/g" -e "s/@SHORT_VERSION@/$short_version/g" \
    -e "s/@BUILD_VERSION@/$build_version/g" packaging/macos/Info.plist > "$bundle/Contents/Info.plist"
plutil -lint "$bundle/Contents/Info.plist"
target/release/examples/icons "$staging/source"
for edge in 16 32 128 256 512; do
    cp "$staging/source/lumaview-$edge.png" "$icons/icon_${edge}x${edge}.png"
    cp "$staging/source/lumaview-$((edge * 2)).png" "$icons/icon_${edge}x${edge}@2x.png"
done
iconutil -c icns "$icons" -o "$bundle/Contents/Resources/LumaView.icns"
cp LICENSE THIRD_PARTY.md target/THIRD-PARTY-NOTICES.txt target/RUST-COPYRIGHT.html "$bundle/Contents/Resources/"
cp QUICKSTART.md "$bundle/Contents/Resources/README.md"
codesign --force --sign - --timestamp=none "$bundle"
codesign --verify --strict "$bundle"
"$bundle/Contents/MacOS/LumaView" --version | grep -F "LumaView $version"
ditto -c -k --keepParent --sequesterRsrc "$bundle" "$staging/$name.app.zip"
ln -s /Applications "$staging/disk/Applications"
hdiutil create -format UDZO -volname LumaView -srcfolder "$staging/disk" "$staging/$name.dmg"
python3 scripts/verify_dmg.py "$staging/$name.dmg"
(cd "$staging" && shasum -a 256 "$name.app.zip" "$name.dmg" > "$name.sha256")
mv "$staging/$name.app.zip" "$staging/$name.dmg" "$staging/$name.sha256" dist/
