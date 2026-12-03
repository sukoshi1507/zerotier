#!/bin/sh
# SPDX-License-Identifier: MIT
# Builds the Debian package (arm64, statically linked).  packaging/build-deb.sh [--revision rev1]
# Needs the aarch64 Rust target and aarch64-linux-gnu-gcc (see .cargo/config.toml).
# Output: dist/ZeroTier_<version>_<revision>_arm64.deb
set -eu
ROOT=$(cd "$(dirname "$0")/.." && pwd)
CARGO=${CARGO:-cargo}
REVISION=rev1
while [ $# -gt 0 ]; do
    case "$1" in
        --revision) shift; REVISION=$1 ;;
        *) echo "unknown option: $1" >&2; exit 2 ;;
    esac
    shift
done
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)
[ -n "$VERSION" ] || { echo "cannot read the version from Cargo.toml" >&2; exit 1; }
NAME=ZeroTier_${VERSION}_${REVISION}_arm64
STAGE="$ROOT/dist/deb/$NAME"
OUT="$ROOT/dist/$NAME.deb"

("$CARGO" build --release --target aarch64-unknown-linux-gnu -p zerotier-app)
BIN="$ROOT/target/aarch64-unknown-linux-gnu/release/zerotier"
[ -x "$BIN" ] || { echo "missing $BIN" >&2; exit 1; }

rm -rf "$STAGE"
install -d -m 755 "$STAGE/DEBIAN" "$STAGE/usr/bin" "$STAGE/usr/lib/zerotier-cardputer" \
    "$STAGE/usr/share/APPLaunch/applications" "$STAGE/usr/share/APPLaunch/share/images" "$STAGE/usr/share/doc/zerotier-cardputer"
install -m 755 "$BIN" "$STAGE/usr/bin/zerotier-cardputer"
install -m 755 "$ROOT/packaging/zerotier-setup" "$STAGE/usr/lib/zerotier-cardputer/zerotier-setup"
ICON=
if [ -f "$ROOT/assets/images/zerotier.png" ]; then
    install -m 644 "$ROOT/assets/images/zerotier.png" "$STAGE/usr/share/APPLaunch/share/images/zerotier-cardputer.png"
    ICON="Icon=share/images/zerotier-cardputer.png"
fi
cat > "$STAGE/usr/share/APPLaunch/applications/zerotier-cardputer.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=ZeroTier
Comment=ZeroTier client for CardputerZero
Exec=/usr/bin/zerotier-cardputer
X-Gh0st-Permissions=network
$ICON
Terminal=false
Categories=Network;
StartupNotify=false
DESKTOP
chmod 644 "$STAGE/usr/share/APPLaunch/applications/zerotier-cardputer.desktop"
install -m 644 "$ROOT/README.md" "$STAGE/usr/share/doc/zerotier-cardputer/README.md"
install -m 644 "$ROOT/LICENSE" "$STAGE/usr/share/doc/zerotier-cardputer/copyright"

SIZE=$(du -sk --exclude=DEBIAN "$STAGE" | cut -f1)
cat > "$STAGE/DEBIAN/control" <<CONTROL
Package: zerotier-cardputer
Version: ${VERSION}-${REVISION}
Architecture: arm64
Maintainer: sukoshi1507 <17269210+sukoshi1507@users.noreply.github.com>
Installed-Size: ${SIZE}
Section: net
Priority: optional
Depends: fonts-noto-cjk
Recommends: zerotier-one
Description: ZeroTier client for CardputerZero
 Shows the node and its networks, joins, connects, disconnects and leaves
 networks from the device keyboard. Talks to the local zerotier-one service
 over its HTTP API; no sudo rule and no zerotier-cli process. Statically
 linked Rust build.
CONTROL
mkdir -p "$ROOT/dist"
dpkg-deb --root-owner-group --build "$STAGE" "$OUT"
echo "== done: $OUT"
