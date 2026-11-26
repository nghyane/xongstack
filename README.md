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

Mở Claude Code trong thư mục repo và nói việc cần làm; `CLAUDE.md` → `AGENTS.md` và các skill trong `.claude/skills/` được nạp sẵn. Ví dụ:
- "Đổi tên app thành *Ghi chú*, id `com.example.notes`" — tên/id nằm ở `apps/desktop/src/project.rs`, `apps/ios/project.yml`, `apps/android` (`applicationId`, `strings.xml`, package Kotlin, `crates/ffi/uniffi.toml`).
- "Thêm màn hình Cài đặt" — theo mẫu `apps/desktop/src/todo/` (model, view, scenarios) + một `Route` trong `app.rs`.
- "Đổi màu chính" — token cùng tên ở `crates/ui/src/tokens.rs`, `DesignTokens.swift`, `DesignTokens.kt`.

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
| Binding + lớp Kotlin (`RustTodoRepository`, lưu file) | `scripts/test-kotlin-jvm.sh` (JVM, thư viện Rust thật) |
| Giao diện desktop | `tools/snap.py` (Xvfb, 2 theme) → **mở ảnh ra nhìn** |
| Android: build, Presenter, giao diện | `./gradlew :app:testDebugUnitTest` (+ ảnh Robolectric 2 theme, xem `apps/android/AGENTS.md`); chưa chạy trên emulator/máy thật |
| UI iOS | **Chưa build** trong môi trường tạo starter; chạy lần đầu trên máy có toolchain |
