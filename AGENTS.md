# AGENTS.md — quy tắc cho coding agent

Đọc file này trước khi sửa code. Mỗi app có `AGENTS.md` riêng với quy tắc nền tảng.

## Kiến trúc (không được phá)
- **Logic và state chỉ nằm trong `crates/core`.** UI không chứa business rule (validate, lọc dữ liệu nghiệp vụ, đồng bộ…). Lọc *hiển thị* (smart list) được phép ở UI.
- `crates/core` không phụ thuộc UI, FFI hay async runtime. Danh sách phát ra dạng snapshot + `VectorDiff` (`eyeball-im`).
- `crates/ffi` là **lớp bọc mỏng**: type mirror (`TodoItem` ← `Todo`), lỗi map sang `uniffi::Error`, index là `u32`. Không thêm logic ở đây.
- Mọi subscription qua FFI: gửi `Reset` trước rồi mới diff, trả `Arc<TaskHandle>`.
- Desktop dùng `app_core` trực tiếp, **không** qua FFI.

## Quy trình cho một tính năng
1. Cập nhật `spec/screens/*.md` (và `design/tokens.json` nếu đổi thiết kế).
2. Core + unit test → `cargo test -p app_core`.
3. FFI + test → `scripts/gen-bindings.sh` (không sửa tay file sinh ra: `apps/ios/Generated/*`, `apps/android/core/src/main/kotlin/dev/starter/core/app_ffi.kt`).
4. Cập nhật `tests/ffi_smoke.py` nếu API FFI đổi.
5. UI từng nền tảng theo `AGENTS.md` của app đó.
6. Chạy `scripts/test-all.sh` trước khi commit.

## Thiết kế
- Token duy nhất: `design/tokens.json`. Mirror ở `apps/desktop/src/theme.rs`, `apps/ios/Sources/Other/DesignSystem.swift`, `apps/android/app/src/main/kotlin/dev/starter/app/designsystem/DesignSystem.kt`. Đổi token thì đổi cả ba.
- Không hard-code màu/cỡ chữ trong màn hình; dùng token.
- Font: Inter (desktop, Android), SF Pro hệ thống (iOS). Copy giao diện bằng tiếng Việt.

## Lệnh
| Việc | Lệnh |
|---|---|
| Test Rust | `cargo test` |
| Lint | `cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings` |
| Sinh binding | `scripts/gen-bindings.sh` |
| Smoke FFI | `scripts/gen-bindings.sh --languages python && python3 -I tests/ffi_smoke.py` |
| Smoke Kotlin (JVM) | `scripts/test-kotlin-jvm.sh` |
| Chạy desktop | `cargo run -p app_desktop` |
| iOS (macOS) | `scripts/build-ios.sh --debug` |
| Android | `scripts/build-android.sh --debug` |

## Môi trường agent trên cloud (Linux)
Làm được: core, FFI, desktop (build + chạy dưới Xvfb + chụp màn hình), smoke test Python/Kotlin JVM.
Không làm được: build iOS (cần macOS). Android cần cài SDK/NDK trước.
