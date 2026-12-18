#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
export PATH="$HOME/.cargo/bin:$PATH"

PKG_NAME="viet-rs"
PKG_VERSION="0.1.0"
ARCH="$(dpkg --print-architecture)"
STAGE_DIR="$ROOT_DIR/dist/${PKG_NAME}_${PKG_VERSION}_${ARCH}"
OUT_DEB="$ROOT_DIR/dist/${PKG_NAME}_${PKG_VERSION}_${ARCH}.deb"

echo "=== [1/4] Build Rust workspace (release) ==="
cd "$ROOT_DIR"
cargo test -p viet-rs-core --quiet
cargo build --release --workspace

echo "=== [2/4] Build Fcitx5 C++ plugin ==="
BUILD_DIR="$ROOT_DIR/fcitx5-plugin/build"
cmake -S "$ROOT_DIR/fcitx5-plugin" -B "$BUILD_DIR" \
    -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_INSTALL_PREFIX=/usr
cmake --build "$BUILD_DIR" -j"$(nproc)"

echo "=== [3/4] Stage Debian package tree ==="
rm -rf "$STAGE_DIR"
mkdir -p "$STAGE_DIR/DEBIAN"
DESTDIR="$STAGE_DIR" cmake --install "$BUILD_DIR"

install -Dm755 "$ROOT_DIR/target/release/viet-rs-settings" "$STAGE_DIR/usr/bin/viet-rs-settings"
install -Dm644 "$ROOT_DIR/assets/viet-rs.svg" "$STAGE_DIR/usr/share/icons/hicolor/scalable/apps/viet-rs.svg"
mkdir -p "$STAGE_DIR/usr/share/applications"
cat > "$STAGE_DIR/usr/share/applications/viet-rs-settings.desktop" <<'EOF'
[Desktop Entry]
Name=Viet-RS Settings
Comment=Cấu hình bộ gõ tiếng Việt lõi Rust (Fcitx5)
Exec=/usr/bin/viet-rs-settings
Icon=viet-rs
Terminal=false
Type=Application
Categories=Settings;Utility;
Keywords=vietnamese;ime;fcitx5;telex;rust;
EOF

cat > "$STAGE_DIR/DEBIAN/control" <<EOF
Package: ${PKG_NAME}
Version: ${PKG_VERSION}
Section: utils
Priority: optional
Architecture: ${ARCH}
Depends: fcitx5 (>= 5.0.14), libc6, libstdc++6
Maintainer: Pham Quang Khanh <phamquangkhanh2999@users.noreply.github.com>
Description: Rust Vietnamese input method engine (Telex/VNI) for Fcitx5
 Zero-latency Vietnamese typing engine written in Rust with Smart Code/English
 Guard, paired with a native GUI settings utility (viet-rs-settings).
EOF

cat > "$STAGE_DIR/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database /usr/share/applications || true
fi
exit 0
EOF
chmod 755 "$STAGE_DIR/DEBIAN/postinst"

echo "=== [4/4] Build .deb package ==="
dpkg-deb --build --root-owner-group "$STAGE_DIR" "$OUT_DEB"
echo "Done: $OUT_DEB"
