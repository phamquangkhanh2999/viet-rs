#!/usr/bin/env bash
set -euo pipefail

echo "Đang gỡ Viet-RS và khôi phục cấu hình Fcitx5 cũ..."
sudo rm -f /usr/lib/x86_64-linux-gnu/fcitx5/libvietrs.so \
           /usr/share/fcitx5/addon/vietrs.conf \
           /usr/share/fcitx5/inputmethod/vietrs.conf \
           /usr/share/icons/hicolor/scalable/apps/viet-rs.svg

rm -f "$HOME/.local/bin/viet-rs-settings" \
      "$HOME/.local/share/applications/viet-rs-settings.desktop" \
      "$HOME/.local/share/icons/hicolor/scalable/apps/viet-rs.svg"

fcitx5-remote -e 2>/dev/null || true
sleep 1

PROFILE="$HOME/.config/fcitx5/profile"
if [ -f "$PROFILE.bak.lotus" ]; then
    cp "$PROFILE.bak.lotus" "$PROFILE"
    echo "Đã khôi phục $PROFILE từ bản backup Lotus."
fi

nohup fcitx5 -d >/dev/null 2>&1 &
sleep 2
echo "Đã gỡ Viet-RS xong."
