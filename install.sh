#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export PATH="$HOME/.cargo/bin:$PATH"

echo "=== [1/5] Kiểm tra gói build Fcitx5 (C++ headers + cmake) ==="
MISSING_PKGS=()
for pkg in libfcitx5core-dev libfcitx5utils-dev cmake; do
    if ! dpkg -s "$pkg" >/dev/null 2>&1; then
        MISSING_PKGS+=("$pkg")
    fi
done

if [ "${#MISSING_PKGS[@]}" -gt 0 ]; then
    echo "Đang cài các gói còn thiếu: ${MISSING_PKGS[*]}"
    sudo apt-get update
    sudo apt-get install -y "${MISSING_PKGS[@]}"
else
    echo "Đã có đủ libfcitx5core-dev, libfcitx5utils-dev, cmake."
fi

echo "=== [2/5] Biên dịch lõi Rust (viet-rs-core) & GUI (viet-rs-settings) ==="
cd "$ROOT_DIR"
cargo test -p viet-rs-core --quiet
cargo build --release --workspace

echo "=== [3/5] Biên dịch & cài đặt Fcitx5 plugin (libvietrs.so) ==="
BUILD_DIR="$ROOT_DIR/fcitx5-plugin/build"
cmake -S "$ROOT_DIR/fcitx5-plugin" -B "$BUILD_DIR" \
    -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_INSTALL_PREFIX=/usr
cmake --build "$BUILD_DIR" -j"$(nproc)"
sudo cmake --install "$BUILD_DIR"
sudo install -Dm644 "$ROOT_DIR/assets/viet-rs.svg" /usr/share/icons/hicolor/scalable/apps/viet-rs.svg

echo "=== [4/5] Cài đặt Viet-RS Settings GUI & App Launcher ==="
mkdir -p "$HOME/.local/bin" "$HOME/.local/share/applications" "$HOME/.local/share/icons/hicolor/scalable/apps"
install -m 755 "$ROOT_DIR/target/release/viet-rs-settings" "$HOME/.local/bin/viet-rs-settings"
install -m 644 "$ROOT_DIR/assets/viet-rs.svg" "$HOME/.local/share/icons/hicolor/scalable/apps/viet-rs.svg"
cat > "$HOME/.local/share/applications/viet-rs-settings.desktop" <<EOF
[Desktop Entry]
Name=Viet-RS Settings
Comment=Cấu hình bộ gõ tiếng Việt lõi Rust (Fcitx5)
Exec=$HOME/.local/bin/viet-rs-settings
Icon=$HOME/.local/share/icons/hicolor/scalable/apps/viet-rs.svg
Terminal=false
Type=Application
Categories=Settings;Utility;
Keywords=vietnamese;ime;fcitx5;telex;rust;
EOF
update-desktop-database "$HOME/.local/share/applications" 2>/dev/null || true

echo "=== [5/5] Kích hoạt Viet-RS trong Fcitx5 (giữ nguyên phím tắt Ctrl+Space) ==="
# Dừng fcitx5 trước khi sửa profile (tránh fcitx5 cũ ghi đè lại file profile khi thoát)
fcitx5-remote -e 2>/dev/null || true
sleep 1

PROFILE="$HOME/.config/fcitx5/profile"
if [ -f "$PROFILE" ]; then
    if [ ! -f "$PROFILE.bak.lotus" ]; then
        cp "$PROFILE" "$PROFILE.bak.lotus"
        echo "Đã backup profile cũ tại: $PROFILE.bak.lotus"
    fi
    if grep -q '^Name=lotus$' "$PROFILE"; then
        sed -i 's/^Name=lotus$/Name=vietrs/' "$PROFILE"
    elif ! grep -q '^Name=vietrs$' "$PROFILE"; then
        echo "Lưu ý: Hãy mở Fcitx5 Configuration để thêm 'Viet-RS' vào danh sách bộ gõ."
    fi
fi

# Khởi động lại Fcitx5 để nạp plugin mới
nohup fcitx5 -d >/dev/null 2>&1 &
sleep 2
fcitx5-remote -s vietrs 2>/dev/null || true

echo ""
echo "HOÀN TẤT! Viet-RS đã sẵn sàng."
echo "- Phím tắt chuyển Việt/Anh vẫn giữ nguyên: Ctrl+Space (hoặc Super+Space)."
echo "- Mở ứng dụng 'Viet-RS Settings' từ menu Ubuntu để tinh chỉnh hoặc gõ thử."
echo "- Nếu muốn quay lại Lotus bất cứ lúc nào: chạy $ROOT_DIR/uninstall.sh"
