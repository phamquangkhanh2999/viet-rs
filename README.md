# Viet-RS

Bộ gõ tiếng Việt siêu nhẹ, không độ trễ viết bằng **Rust**, tích hợp trực tiếp vào **Fcitx5** trên Ubuntu (Wayland & X11), tối ưu đặc biệt cho lập trình viên gõ xen kẽ **Tiếng Việt + Tiếng Anh + Code**.

## Tính năng chính

- **Lõi Rust không độ trễ (`0ms`):** Biên dịch thành thư viện tĩnh (`libviet_rs_core.a`) gắn trực tiếp vào tiến trình Fcitx5 — không cần daemon phụ, không có khoảng trễ commit/backspace nhân tạo.
- **Telex & VNI đầy đủ:**
  - Nguyên âm kép `ươ` thông minh (`dduocwj` → `được`, `nuocws` → `nước`, `truongwf` → `trường`).
  - Bỏ dấu tự do, hỗ trợ cả kiểu dấu mới (`hoà, khoẻ, thuý`) lẫn kiểu cũ (`hòa, khỏe, thúy`).
  - Hủy dấu bằng phím lặp (`aaa` → `aa`, `ddd` → `dd`, `ass` → `as`).
  - Gõ `w` → `ư` sau phụ âm (`tw` → `tư`), vẫn giữ nguyên `w` ở đầu từ (`word`, `while`, `width`).
- **Smart Code / English Guard:**
  - Kiểm tra âm vị tiếng Việt thực (phụ âm đầu/cuối, vần, luật dấu sắc/nặng với `c/ch/p/t`).
  - Tự động khôi phục ASCII gốc cho từ tiếng Anh, từ khóa lập trình (`for`, `struct`, `async`, `switch`, `return`, `error`, `server`, `git push`...) và định danh `camelCase`, `snake_case`, có số (`utf8`, `v2`).
- **Giữ nguyên phím tắt Fcitx5:** Tiếp tục dùng `Ctrl+Space` / `Super+Space` để chuyển Việt ↔ Anh như cũ.
- **App cấu hình GUI (`Viet-RS Settings`):** Giao diện Rust (`eframe/egui`) dark mode, hỗ trợ cấu hình Telex/VNI, danh sách app tự động gõ tiếng Anh (ví dụ Terminal) và ô gõ thử trực tiếp; lưu xong Fcitx5 tự nhận ngay không cần restart.

## Kiến trúc

```mermaid
flowchart LR
    App["Ubuntu Apps (VS Code, Brave, Terminal...)"] <--> Fcitx5["Fcitx5 (Wayland / X11)"]
    Fcitx5 <--> Bridge["libvietrs.so (C++ Fcitx5 Bridge)"]
    Bridge <--> Core["viet-rs-core (Rust Staticlib: Telex/VNI + Code Guard)"]
    GUI["Viet-RS Settings (Rust GUI)"] -->|~/.config/viet-rs/config.conf| Core
```

## Cấu trúc thư mục

```text
viet-rs/
├── core/                  # Lõi Rust Telex/VNI + Smart Code Guard + C FFI (viet_rs.h)
├── fcitx5-plugin/         # Cầu nối C++ mỏng tích hợp vào Fcitx5
├── gui/                   # Ứng dụng GUI cấu hình & gõ thử (viet-rs-settings)
├── assets/                # Icon SVG (viet-rs.svg)
├── scripts/build-deb.sh   # Script đóng gói file cài đặt .deb cho Ubuntu
├── install.sh             # Cài đặt nhanh 1 lệnh từ source (tự backup profile Fcitx5 cũ)
└── uninstall.sh           # Gỡ cài đặt và khôi phục bộ gõ cũ
```

## Cài đặt nhanh trên Ubuntu (1 lệnh)

> Yêu cầu: Ubuntu đang dùng `fcitx5` và đã cài Rust (`rustup`). Script sẽ tự cài `libfcitx5core-dev`, `libfcitx5utils-dev`, `cmake` nếu máy chưa có, backup profile cũ tại `~/.config/fcitx5/profile.bak.lotus` và kích hoạt `Viet-RS`.

```bash
git clone https://github.com/phamquangkhanh2999/viet-rs.git
cd viet-rs
./install.sh
```

Sau khi cài xong:
- Bấm **`Ctrl+Space`** (hoặc `Super+Space`) để bật/tắt tiếng Việt.
- Mở **Viet-RS Settings** từ menu ứng dụng Ubuntu (hoặc chạy `viet-rs-settings`) để tùy chỉnh.

## Đóng gói file `.deb` (cài 1-click trên mọi máy Ubuntu)

Để đóng gói toàn bộ (`libvietrs.so` + cấu hình Fcitx5 + `viet-rs-settings` + icon menu) thành 1 file `.deb` duy nhất:

```bash
./scripts/build-deb.sh
sudo apt install ./dist/viet-rs_0.1.0_amd64.deb
```

Ngoài ra, workflow GitHub Actions tại [`.github/workflows/build-deb.yml`](.github/workflows/build-deb.yml) cũng tự động build sẵn file `.deb` trên mỗi lần push lên nhánh `main` (có thể tải trực tiếp trong tab **Actions → Artifacts** của repo).

## Gỡ cài đặt & quay lại bộ gõ cũ

```bash
./uninstall.sh
```

## Chạy kiểm thử lõi Rust

```bash
cargo test --workspace
```
