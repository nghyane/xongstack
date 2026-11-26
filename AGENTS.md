# AGENTS.md

Đọc trước: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) (code ở đâu), [docs/DESIGN.md](docs/DESIGN.md) (component), [docs/DECISIONS.md](docs/DECISIONS.md) (đừng lặp lỗi cũ). Mỗi app có `AGENTS.md` riêng.

## Nguyên tắc

1. **Sửa ở tầng sở hữu thay đổi** (bảng "Muốn đổi… thì sửa ở đâu" trong ARCHITECTURE). Lỗi hiển thị lặp ở nhiều nơi → sửa component, không vá màn hình.
2. **Màn hình chỉ ghép component.** Thiếu kiểu → thêm/sửa component + gallery. Khoảng cách chỉ từ `layout::*` (token), không số tay.
3. **Logic có test, giao diện có ảnh.** Quyết định của màn hình nằm trong `model.rs` (unit test); trạng thái nhìn thấy nằm trong `scenarios.rs` (ảnh).
4. **Không sửa tay file sinh ra**: `crates/ui/src/tokens.rs`, `apps/ios/Sources/Other/DesignTokens.swift`, `apps/android/.../designsystem/DesignTokens.kt` (← `scripts/gen-tokens.py`); `apps/ios/Generated/*`, `apps/android/core/.../app_ffi.kt` (← `scripts/gen-bindings.sh`).
5. Copy tiếng Việt. Chỉ chế độ tối.

## Vòng làm việc

```bash
# 1. sửa
# 2. logic
cargo test --workspace
# 3. giao diện: chụp, rồi MỞ ẢNH ra xem (target/snapshots/index.png là ảnh tổng)
python3 -I tools/snap.py                    # hoặc: tools/snap.py gallery default
python3 -I tools/snap.py --compare DIR      # so với ảnh đã duyệt, xuất diff-*.png
python3 -I tools/keylines.py target/snapshots/default.png --box 336 165 1016 560   # căn lề bằng số
# 4. trước khi commit
scripts/test-all.sh
```

Thêm trạng thái để review = thêm một `Scenario` vào `apps/desktop/src/scenarios.rs`.
Motion: `DISPLAY=:99 python3 -I tools/capture-motion.py out.gif "click 1" "sleep 0.5"` rồi soi từng khung.
Đo bề mặt trên ảnh: `python3 -I tools/measure-surface.py shot.png x y [--scale 3]`.

## Một tính năng mới

1. Spec: `spec/screens/*.md` (hành vi, phím, motion, co giãn).
2. Core + test → FFI → `scripts/gen-bindings.sh` → `tests/ffi_smoke.py` nếu API đổi.
3. Desktop: model + test → component (nếu cần) → view → scenario → snap.
4. iOS / Android theo `AGENTS.md` của app.

## Môi trường cloud (Linux)

Làm được: core, FFI, desktop (build, test, Xvfb, chụp, GIF), smoke Python + Kotlin JVM.
Không làm được: build iOS (cần macOS); Android cần cài SDK/NDK.
