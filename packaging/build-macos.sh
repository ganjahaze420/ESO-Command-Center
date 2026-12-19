#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
[[ $(uname -s) == Darwin ]]
version=$(awk -F'"' '/^version = /{print $2;exit}' Cargo.toml)
name='ESO Command Center'
exe=eso-command-center-native
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
app="$stage/volume/$name.app"
bin="$app/Contents/MacOS/$exe"
resources="$app/Contents/Resources"
icons="$stage/Compass.iconset"
mkdir -p "$app/Contents/MacOS" "$resources" "$icons" dist
export MACOSX_DEPLOYMENT_TARGET=12.0
for arch in aarch64 x86_64; do
  cargo build --locked --release --target "$arch-apple-darwin"
done
target=${CARGO_TARGET_DIR:-target}
lipo -create "$target/aarch64-apple-darwin/release/$exe" "$target/x86_64-apple-darwin/release/$exe" -output "$bin"
lipo -verify_arch arm64 x86_64 "$bin"
chmod 755 "$bin"
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" assets/compass.png --out "$icons/icon_${size}x${size}.png" >/dev/null
  sips -z "$((size*2))" "$((size*2))" assets/compass.png --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$resources/Compass.icns"
cp packaging/{ThirdParty,Dictionary-notices,Font-Licenses}.txt CREDITS.md RELEASE-NOTES.md "$resources/"
cat >"$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>com.esocommandcenter.desktop</string>
<key>CFBundleName</key><string>$name</string>
<key>CFBundleDisplayName</key><string>$name</string>
<key>CFBundleExecutable</key><string>$exe</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleIconFile</key><string>Compass</string>
<key>CFBundleShortVersionString</key><string>${version%%-*}</string>
<key>CFBundleVersion</key><string>${GITHUB_RUN_NUMBER:-7}</string>
<key>LSMinimumSystemVersion</key><string>12.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - --timestamp=none "$app"
codesign --verify --strict --verbose=2 "$app"
"$bin" --offline-check
ln -s /Applications "$stage/volume/Applications"
cp docs/Closed-beta.md "$stage/volume/Read me.txt"
out="dist/ESO-Command-Center-$version-macOS-Universal.dmg"
hdiutil create -volname "$name" -srcfolder "$stage/volume" -format UDZO -ov "$out"
hdiutil verify "$out"
