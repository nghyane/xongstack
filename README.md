# Rust Multiplatform Starter

Một codebase logic, ba UI native:

```
                ┌──────────────────────────────┐
                │  crates/core  (Rust)         │  state · logic · diff stream
                └──────┬──────────────┬────────┘
       dùng trực tiếp  │              │ crates/ffi (uniffi 0.32)
                ┌──────┴───┐ ┌────────┴─┐ ┌──────────┐
                │ desktop  │ │   iOS    │ │ Android  │
                │  GPUI    │ │ SwiftUI  │ │ Compose  │
                └──────────┘ └──────────┘ └──────────┘
```

Kiến trúc lấy từ **Element X** (matrix-rust-sdk + uniffi + SwiftUI + Compose), thêm desktop GPUI.

![](design/screenshots/desktop-dark.png)

Motion (tick → thêm → gắn sao → xoá → hoàn tác → bàn phím): ![](design/screenshots/desktop-motion.gif)

Style đo từ ảnh tham chiếu — xem `design/reference-spec.md` (đo được / suy ra). Đặt cạnh nhau: ![](design/screenshots/reference-vs-ours.png)

## Cấu trúc

| Đường dẫn | Nội dung |
|---|---|
| `crates/core` | Logic + state (`TodoStore`, snapshot + `VectorDiff` stream). Không UI, không FFI, không runtime. |
| `crates/ffi` | Lớp uniffi mỏng: `TodoService`, `TodoListListener`, `TaskHandle`, async qua tokio. |
| `crates/uniffi-bindgen` | CLI bindgen ghim cùng phiên bản uniffi. |
| `apps/desktop` | GPUI (`gpui-kit` 0.7) dùng thẳng `app_core`. |
| `apps/ios` | SwiftUI, MVVM + proxy (XcodeGen). |
| `apps/android` | Compose, Presenter pattern (Gradle). |
| `design/` | `tokens.json` (một bảng màu tối đo từ tham chiếu, vai trò màu, luật tương phản, số đo tham chiếu, motion, radius, size), `reference-spec.md`, font Inter + Playfair Display (OFL), ảnh chụp & GIF. |
| `docs/LESSONS.md` | Đúc kết kinh nghiệm + checklist "màn hình xong". |
| `tools/` | `capture-motion.py` (quay GIF motion dưới Xvfb), `measure-surface.py` (đo nền/viền/bóng của bề mặt trên ảnh). |
| `spec/screens/` | Spec màn hình dùng chung cho cả 3 nền tảng. |
| `tests/` | Smoke test FFI bằng Python và Kotlin/JVM (chạy trên Linux CI). |
| `scripts/` | Build, sinh binding, sinh tokens (`gen-tokens.py`), kiểm tương phản (`check-contrast.py`). |

## Bắt đầu

```bash
# Rust: test core + ffi
cargo test

# Desktop
cargo run -p app_desktop

# Mọi kiểm tra chạy được trên Linux (fmt, clippy, test, FFI smoke, build desktop)
scripts/test-all.sh
```

**iOS** (macOS + Xcode):
```bash
rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
brew install xcodegen
scripts/build-ios.sh --debug
cd apps/ios && xcodegen generate && open TodoApp.xcodeproj
```

**Android** (Android SDK + NDK):
```bash
cargo install cargo-ndk
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
export ANDROID_NDK_HOME=$ANDROID_HOME/ndk/<version>
scripts/build-android.sh --debug
cd apps/android && gradle wrapper && ./gradlew :app:installDebug
```

Linux cần thêm thư viện hệ thống cho GPUI:
`libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libvulkan-dev libxcb1-dev libfontconfig-dev libfreetype-dev`.

## Luồng dữ liệu (giống nhau ở mọi nền tảng)

1. Màn hình `subscribe` → nhận **toàn bộ danh sách trước** (`Reset`), sau đó là các **diff** (`PushBack`, `Set`, `Remove`…).
2. Người dùng thao tác → gọi method của core (`add`, `toggle`…). UI **không tự sửa** danh sách.
3. Core phát diff → UI áp diff vào bản sao của nó → vẽ lại.
4. Subscription sống theo `TaskHandle` (mobile) / `Task` (GPUI); huỷ khi rời màn hình.

## Đã kiểm chứng gì

| Phần | Cách kiểm |
|---|---|
| Core, FFI | `cargo test` |
| Binding (object, lỗi, listener, async, TaskHandle) | `tests/ffi_smoke.py` qua binding Python |
| Lớp Kotlin (`RustTodoRepository`, `callbackFlow`) | `scripts/test-kotlin-jvm.sh` trên JVM |
| Tokens & font | `gen-tokens.py --check` (không lệch), `check-reference.py` (khớp số đo tham chiếu), `check-contrast.py` (WCAG AA), `check-edges.py` (bề mặt + vai trò màu), `check-fonts.py` (đủ tiếng Việt) |
| Desktop GPUI | Build + chạy, thao tác thật, chụp ảnh + quay GIF motion, soi từng khung hình |
| iOS, Android UI | **Chưa build** trong môi trường tạo starter (không có Xcode / Android SDK). Chạy lần đầu trên máy có toolchain. |

## Thêm tính năng mới

1. Viết/cập nhật spec trong `spec/screens/`.
2. Core: thêm state + method + test trong `crates/core`.
3. FFI: bọc mỏng trong `crates/ffi`, chạy `scripts/gen-bindings.sh`.
4. UI: mỗi nền tảng một màn hình theo pattern sẵn có (xem `AGENTS.md` từng app).
