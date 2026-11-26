# xong — Rust Multiplatform Starter

![](design/brand/wordmark-light.png)

*Việc gì cũng xong.* Một lõi Rust, ba UI native, một thương hiệu. Ví dụ: app việc cần làm **xong**.

```
            crates/core   state · logic · diff stream (Rust)
             │        │
   dùng thẳng│        │crates/ffi (uniffi)
             │        ├──────────────┐
      apps/desktop   apps/ios      apps/android
      GPUI           SwiftUI       Compose
      + crates/ui (design system desktop)
```

Kiến trúc lấy từ Element X (matrix-rust-sdk + uniffi + SwiftUI + Compose), thêm desktop GPUI.

| Sáng | Tối |
|---|---|
| ![](design/screenshots/desktop-light.png) | ![](design/screenshots/desktop-dark.png) |

Bảng lệnh (Ctrl K) · Xong hết rồi:

| | |
|---|---|
| ![](design/screenshots/palette-light.png) | ![](design/screenshots/celebrate-dark.png) |

Nhận diện thương hiệu: [docs/BRAND.md](docs/BRAND.md)

Mọi component, mọi trạng thái (`--gallery`): [sáng](design/screenshots/gallery-light.png) · [tối](design/screenshots/gallery-dark.png)

## Chạy

```bash
cargo run -p app_desktop                       # app
cargo run -p app_desktop -- --gallery          # mọi component, mọi trạng thái
cargo run -p app_desktop -- --theme dark       # ép theme (mặc định theo hệ thống)
cargo run -p app_desktop -- --list             # các trạng thái dựng sẵn (scenario)
cargo run -p app_desktop -- --scenario toast   # mở đúng một trạng thái
cargo run -p app_desktop -- --data /tmp/t.json # dùng file dữ liệu khác (mặc định: thư mục dữ liệu người dùng)
scripts/test-all.sh                            # mọi kiểm tra chạy được trên Linux
python3 -I tools/snap.py                       # chụp mọi scenario, sáng + tối → target/snapshots/
```

## Dùng làm khung cho dự án khác

```bash
# 1. Tên và id của app: sửa project.json (name, appId, package), rồi
python3 -I scripts/gen-project.py     # đổi ở mọi nền tảng, chuyển package Kotlin
python3 -I tools/brand.py             # wordmark, icon app
# 2. Màu, chữ, khoảng cách, icon: design/tokens.json, design/icons/ → scripts/gen-tokens.py, gen-icons.py
# 3. Màn hình mới (desktop): tạo khung chuẩn + nối vào app + scenario
python3 -I scripts/new-screen.py settings "Cài đặt"
```
Thay tính năng ví dụ (todo) bằng domain của bạn: giữ hình dạng `Store → subscribe() (snapshot + diff) → method trả Result`, lưu qua `TodoStorage` (`crates/core/src/storage.rs`).

iOS: `scripts/build-ios.sh --debug`, rồi `cd apps/ios && xcodegen generate` (cần macOS + Xcode + xcodegen).
Android: `scripts/build-android.sh --debug`, rồi `cd apps/android && ./gradlew :app:installDebug` (cần SDK + NDK + cargo-ndk).
Linux cần thêm cho GPUI: `libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libvulkan-dev libxcb1-dev libfontconfig-dev libfreetype-dev`.

## Đọc tiếp

| Tài liệu | Trả lời câu hỏi |
|---|---|
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Code nằm ở đâu, dữ liệu chảy thế nào, muốn đổi X thì sửa file nào |
| [docs/BRAND.md](docs/BRAND.md) | Thương hiệu xong: logo, màu ngọc, chữ, giọng văn, tài sản |
| [docs/DESIGN.md](docs/DESIGN.md) | Ngôn ngữ thiết kế: nguyên tắc, màu sáng/tối, chữ, keyline, component, UX |
| [docs/DECISIONS.md](docs/DECISIONS.md) | Các quyết định đã chốt và lý do (đừng làm lại lỗi cũ) |
| [AGENTS.md](AGENTS.md) | Quy trình làm việc + cách tự kiểm chứng (cho người và agent) |
| [spec/screens/todo-list.md](spec/screens/todo-list.md) | Màn hình todo: hành vi, phím, motion, co giãn |

## Trạng thái kiểm chứng

| Phần | Kiểm bằng |
|---|---|
| Core (cả lưu file), FFI, design system, logic màn hình desktop | `cargo test --workspace` |
| Tương tác desktop (phím, focus, gõ chữ) | test GPUI headless trong `cargo test -p app_desktop` |
| Đổi tên app / tạo màn hình mới | `scripts/test-rename.sh`, `scripts/test-new-screen.sh` (chạy trên bản sao) |
| Binding (object, lỗi, listener, async) | `tests/ffi_smoke.py` (Python) |
| Lớp Kotlin (`RustTodoRepository`) | `scripts/test-kotlin-jvm.sh` (JVM) |
| Token, tương phản, font tiếng Việt | `scripts/check-design.py` |
| Giao diện desktop | `tools/snap.py` (Xvfb, 2 theme) + `tools/keylines.py` (căn lề bằng số) |
| Android: build, Presenter, giao diện | `scripts/test-android.sh` (unit test JVM) + `tools/snap-android.sh` (Robolectric, 2 theme); chưa chạy trên emulator/máy thật |
| UI iOS | **Chưa build** trong môi trường tạo starter; chạy lần đầu trên máy có toolchain |
