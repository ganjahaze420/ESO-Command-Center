#!/usr/bin/env bash
# Build on a prepared x86-64 Linux developer machine with cached dependencies.
set -euo pipefail
cd "$(dirname "$0")/.."
name=eso-command-center-native
version=$(awk -F'"' '/^version = /{print $2;exit}' Cargo.toml)
# Debian sorts a tilde prerelease before the matching stable version.
version="${version/-/\~}"
test "$(dpkg --print-architecture)" = amd64
cargo build --offline --locked --release
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
chmod 755 "$stage"
install -Dm755 "${CARGO_TARGET_DIR:-target}/release/$name" "$stage/usr/bin/$name"
strip --strip-unneeded "$stage/usr/bin/$name"
"$stage/usr/bin/$name" --offline-check
install -Dm644 packaging/$name.desktop "$stage/usr/share/applications/$name.desktop"
install -Dm644 assets/compass.png "$stage/usr/share/icons/hicolor/128x128/apps/$name.png"
cargo run --offline --locked --release --example install_icons -- "$stage/usr/share/icons/hicolor"
doc="$stage/usr/share/doc/$name"
install -Dm644 packaging/Offline.txt "$doc/README"
install -Dm644 packaging/ThirdParty.txt "$doc/copyright"
install -Dm644 packaging/Font-Licenses.txt "$doc/Font-Licenses.txt"
install -Dm644 packaging/Dictionary-notices.txt "$doc/Dictionary-notices.txt"
install -Dm644 packaging/Beta9-notices.txt "$doc/Beta9-notices.txt"
mkdir "$stage/DEBIAN"
cat > "$stage/DEBIAN/control" <<CONTROL
Package: $name
Version: $version
Section: games
Priority: optional
Architecture: amd64
Maintainer: ESO Command Center <local@localhost.invalid>
Installed-Size: $(du -sk "$stage/usr" |cut -f1)
Depends: cups-client, libc6 (>= 2.39), libgcc-s1, libpulse0, libdbus-1-3
Description: Offline ESO Command Center for Linux
 Manage tasks, builds, companions, notes and economy records locally.
 Includes embedded reference data and nine synthesized fantasy sounds.
 No account, advertising, tracking or remote services.
CONTROL
dpkg-deb --root-owner-group -Zxz -z5 --build "$stage" "${1:-${name}_${version}_amd64.deb}"
