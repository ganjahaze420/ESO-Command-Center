#!/bin/bash
# Run from the repository root for both the universal DMG and native ZIPs.
set -euo pipefail
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
icons="$stage/Compass.iconset"
mkdir "$icons"
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" assets/compass.png --out "$icons/icon_${size}x${size}.png" >/dev/null
  sips -z "$((size*2))" "$((size*2))" assets/compass.png --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$1"
iconutil -c iconset "$1" -o "$stage/check.iconset"
test -s "$stage/check.iconset/icon_128x128.png"
