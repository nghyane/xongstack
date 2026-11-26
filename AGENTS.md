# AGENTS.md

Đọc trước: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) (code ở đâu), [docs/DESIGN.md](docs/DESIGN.md) (ngôn ngữ thiết kế, component), [docs/BRAND.md](docs/BRAND.md) (thương hiệu xong, giọng văn), [docs/DECISIONS.md](docs/DECISIONS.md) (đừng lặp lỗi cũ). Mỗi app có `AGENTS.md` riêng.

## Cách làm việc (mọi việc, mọi lần)

1. **Đọc đúng yêu cầu.** Tách: người dùng *nói gì*, *muốn đạt gì*, mình *đang đoán gì*. Phạm vi thay đổi = phạm vi yêu cầu: hỏi về một nút thì không đổi cả style. Câu hỏi thì trả lời trước.
2. **Hỏi khi lựa chọn đắt hoặc khó lùi** (bỏ một khả năng, đổi hướng thiết kế, xoá dữ liệu, push). Còn lại tự chọn mặc định hợp lý và nói rõ đã chọn gì.
3. **Viết spec trước code** khi việc lớn hơn một chỗ sửa. Vá theo từng lời chê làm style trộn.
4. **Phản hồi là triệu chứng.** Hỏi "vì sao lỗi này *có thể* xảy ra?", sửa ở tầng sở hữu, tìm mọi chỗ cùng gốc (kể cả helper dùng chung). Một vùng bị chê lần hai → dừng vá, làm lại từ spec.
5. **Kiểm bằng bằng chứng đúng tầm câu nói**: build mới, ảnh kích thước thật, cả hai theme, đo đủ RGB. Điều kiểm được thì kiểm, không trả lời theo trí nhớ.
6. **Báo cáo trung thực**: kết quả trước; đã kiểm gì, *chưa* kiểm gì; không tự chấm điểm khi chưa có chuẩn so.
7. **Quyết định đổi → sửa đúng dòng cũ** trong `docs/DECISIONS.md`, không để hai luật mâu thuẫn.

Chi tiết và lỗi thật đằng sau từng mục: skill `working-method`, `ui-design`, `ui-architecture`, `ui-review` (`.claude/skills/`).

## Nguyên tắc

1. **Sửa ở tầng sở hữu thay đổi** (bảng "Muốn đổi… thì sửa ở đâu"). Lỗi hiển thị lặp ở nhiều nơi → sửa component hoặc token, không vá màn hình.
2. **Màn hình chỉ ghép component.** Thiếu kiểu → thêm/sửa component + gallery. Khoảng cách chỉ từ `layout::*`.
3. **Logic có test, giao diện có ảnh.** Quyết định nằm trong `model.rs` / `commands.rs` (unit test); trạng thái nhìn thấy nằm trong `scenarios.rs` (ảnh, cả hai theme).
4. **Không sửa tay file sinh ra**: `apps/desktop/src/project.rs`, tên/id trong `apps/ios/project.yml`, `build.gradle.kts`, `strings.xml` (← `scripts/gen-project.py` từ `project.json`); `crates/ui/src/icons.rs`, `design/icons/svg/*`, `res/drawable/ic_*.xml`, `Assets.xcassets/Icons` (← `scripts/gen-icons.py`); `crates/ui/src/tokens.rs`, `apps/ios/Sources/Other/DesignTokens.swift`, `apps/android/.../designsystem/DesignTokens.kt` (← `scripts/gen-tokens.py`); `apps/ios/Generated/*`, `apps/android/core/.../app_ffi.kt` (← `scripts/gen-bindings.sh`).
5. Copy tiếng Việt. Sáng và tối luôn cùng được kiểm.

## Vòng làm việc

```bash
# 1. sửa
# 2. logic
cargo test --workspace
# 3. giao diện: chụp (tự build), rồi MỞ ẢNH ra xem ở kích thước thật
python3 -I tools/snap.py                      # mọi scenario + gallery, sáng + tối
python3 -I tools/snap.py default --theme dark # chỉ một
python3 -I tools/snap.py --compare DIR        # so với ảnh đã duyệt, xuất diff-*.png
python3 -I tools/keylines.py target/snapshots/default-light.png --box 220 0 900 500   # căn lề bằng số
# 4. trước khi commit
scripts/test-all.sh
```

Thêm màn hình (desktop) = `python3 -I scripts/new-screen.py <tên> "<Tiêu đề>"` (khung chuẩn + nối vào app + scenario).
Đổi tên / id app = sửa `project.json` rồi `python3 -I scripts/gen-project.py`.
Sửa `gen-project.py` / `new-screen.py` / marker `@new-screen` → chạy `scripts/test-rename.sh` / `scripts/test-new-screen.sh` (bản sao, target riêng).
Tương tác desktop (phím, focus, gõ chữ): test GPUI headless trong `apps/desktop/src/todo/view_tests.rs`; lỗi tương tác → viết test tái hiện **trước**, thấy nó đỏ, rồi mới sửa.

Thêm trạng thái để review = một mục trong `apps/desktop/src/<screen>/scenarios.rs`.
Thêm lệnh = một mục trong `apps/desktop/src/commands.rs` (+ nhánh `run`, + `bind_keys` nếu có phím).
Motion: `DISPLAY=:99 python3 -I tools/capture-motion.py out.gif "click 1" "sleep 0.5"` rồi soi từng khung.
Bộ icon (3 nền tảng): sửa `design/icons/icons.json` (+ SVG Lucide trong `design/icons/lucide/`) rồi `python3 -I scripts/gen-icons.py`; không dùng icon ngoài bộ.
Tài sản thương hiệu (icon app, logo, bảng nhận diện): `python3 -I tools/brand.py` — đổi màu/font thương hiệu ở token rồi chạy lại, không sửa ảnh tay. Giọng văn: `docs/BRAND.md`.

## Một tính năng mới

1. Spec: `spec/screens/*.md` (hành vi, phím, motion, co giãn); thiết kế mới → `docs/DESIGN.md` trước.
2. Core + test → FFI → `scripts/gen-bindings.sh` → `tests/ffi_smoke.py` nếu API đổi.
3. Desktop: model/commands + test → component (nếu cần) → view → scenario → snap (2 theme).
4. iOS / Android theo `AGENTS.md` của app.

## Môi trường cloud (Linux)

Làm được: core, FFI, desktop (build, test, test tương tác headless, Xvfb, chụp, đo keyline, GIF, chạy app thật với `--data`), smoke Python + Kotlin JVM; Android sau `scripts/setup-android-sdk.sh`: build APK debug, unit test, ảnh Robolectric sáng + tối (`scripts/test-android.sh`, `tools/snap-android.sh`).
Không làm được: build iOS (cần macOS); chạy app Android thật (không emulator) và `.so` Rust cho Android (cần NDK, chưa cài).
