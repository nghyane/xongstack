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

## Thiết kế & motion
- Token duy nhất: `design/tokens.json` (**một bảng màu tối** đo từ tham chiếu, vai trò màu, contrast rules, motion, radius, size). **Không sửa tay** file sinh ra: `apps/desktop/src/tokens.rs`, `apps/ios/Sources/Other/DesignTokens.swift`, `apps/android/.../designsystem/DesignTokens.kt` → chạy `python3 -I scripts/gen-tokens.py`.
- Thêm cặp màu chữ/nền mới → thêm vào `contrast.rules`; `scripts/check-contrast.py` phải xanh.
- Không hard-code màu/cỡ chữ/duration trong màn hình; dùng token.
- Font: Inter cho UI, Playfair Display cho tiêu đề (desktop, Android); iOS dùng SF Pro + New York (serif hệ thống). Font mới phải qua `scripts/check-fonts.py` (đủ tiếng Việt). Copy giao diện bằng tiếng Việt. Chỉ chế độ tối.
- Style = `design/reference-spec.md` (đo từ EasyComix). Bề mặt: nền phẳng + **một viền 1pt gradient**; ghost = trong suốt + hairline; tag = mặt không viền; nút chính nền kem chữ đen, disabled → ghost. **Không** bóng, glow, gradient fill, Liquid Glass.
- Vai trò màu (`tokens.json > roles`): accent **chỉ** cho chữ thương hiệu, icon tính năng, sao, chữ lỗi — không làm nền/nút/focus/mục chọn. `textTertiary` chỉ cho placeholder/disabled/trang trí; chữ mang thông tin dùng `textSecondary`.
- `check-edges.py`, `check-reference.py` phải xanh. Có ảnh tham chiếu thì **đo toàn bộ trước** (LESSONS H, I), ghi rõ phần tự suy ra.
- **Đọc `docs/LESSONS.md` trước khi làm UI.** Quy tắc cứng rút ra từ đó:
  - Thay đổi layout (thu/giãn hàng) dùng easing `standard`, không `accelerate`. Xoá: animate trước, commit vào core sau.
  - Thao tác phá huỷ phải hoàn tác được; logic hoàn tác ở core.
  - Item đổi vị trí sau thao tác → settle tại chỗ trước khi di chuyển.
  - Ẩn hành động = không render (không `opacity(0)` còn bấm được).
  - Trạng thái không chỉ bằng màu.
  - Hỗ trợ giảm chuyển động trên mọi nền tảng.
  - Focus ring chỉ khi dùng bàn phím; phím 1 ký tự không bind ở tổ tiên của ô nhập.
- Màn hình chỉ "xong" khi qua checklist cuối `docs/LESSONS.md`.

## Lệnh
| Việc | Lệnh |
|---|---|
| Kiểm tra toàn bộ (Linux) | `scripts/test-all.sh` |
| Test Rust | `cargo test` (+ `cargo test -p app_desktop`) |
| Sinh tokens | `python3 -I scripts/gen-tokens.py` |
| Kiểm tương phản | `python3 -I scripts/check-contrast.py` |
| Kiểm quy tắc bề mặt + vai trò màu | `python3 -I scripts/check-edges.py` |
| Kiểm token khớp số đo tham chiếu | `python3 -I scripts/check-reference.py` |
| Đo bề mặt trên ảnh | `python3 -I tools/measure-surface.py shot.png x y [--scale 3]` |
| Kiểm font tiếng Việt | `python3 -I scripts/check-fonts.py` (cần `pip install fonttools`) |
| Quay motion (Xvfb) | `DISPLAY=:99 python3 -I tools/capture-motion.py out.gif "click 1" "sleep 0.5"` |
| Lint | `cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings` |
| Sinh binding | `scripts/gen-bindings.sh` |
| Smoke FFI | `scripts/gen-bindings.sh --languages python && python3 -I tests/ffi_smoke.py` |
| Smoke Kotlin (JVM) | `scripts/test-kotlin-jvm.sh` |
| Chạy desktop | `cargo run -p app_desktop` |
| iOS (macOS) | `scripts/build-ios.sh --debug` |
| Android | `scripts/build-android.sh --debug` |

## Môi trường agent trên cloud (Linux)
Làm được: core, FFI, desktop (build + chạy dưới Xvfb + chụp màn hình + quay GIF motion), smoke test Python/Kotlin JVM.
Nhớ: `cargo clippy` không tạo binary — `cargo build` trước khi chụp kiểm chứng.
Không làm được: build iOS (cần macOS). Android cần cài SDK/NDK trước.
