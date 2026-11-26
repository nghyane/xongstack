# AGENTS.md

Đọc trước: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) (code ở đâu), [docs/DESIGN.md](docs/DESIGN.md) (ngôn ngữ thiết kế, component), [docs/BRAND.md](docs/BRAND.md) (thương hiệu xong, giọng văn), [docs/DECISIONS.md](docs/DECISIONS.md) (đừng lặp lỗi cũ). Mỗi app có `AGENTS.md` riêng.

## Cách làm việc (mọi việc, mọi lần)

1. **Đọc đúng yêu cầu.** Tách: người dùng *nói gì*, *muốn đạt gì*, mình *đang đoán gì*. Phạm vi thay đổi = phạm vi yêu cầu: hỏi về một nút thì không đổi cả style. Câu hỏi thì trả lời trước.
2. **Hỏi khi lựa chọn đắt hoặc khó lùi** (bỏ một khả năng, đổi hướng thiết kế, xoá dữ liệu). Còn lại tự chọn mặc định hợp lý và nói rõ đã chọn gì.
3. **Viết spec trước code** khi việc lớn hơn một chỗ sửa. Vá theo từng lời chê làm style trộn.
4. **Phản hồi là triệu chứng.** Hỏi "vì sao lỗi này *có thể* xảy ra?", sửa ở tầng sở hữu, tìm mọi chỗ cùng gốc. Một vùng bị chê lần hai → dừng vá, làm lại từ spec.
5. **Kiểm bằng mắt và bằng tay, rồi mới bằng số.** Giao diện: chụp, mở ảnh, nhìn như người dùng, gọi tên chỗ tốt/chưa tốt, nghĩ vì sao, sửa, nhìn lại. Luồng chính: chạy app thật và làm thử. Chỉ đo khi mắt không chắc.
6. **Báo cáo trung thực**: kết quả trước; đã kiểm gì, *chưa* kiểm gì; không tự chấm điểm khi chưa có chuẩn so.
7. **Giữ codebase sạch như một dự án thật.** Không thêm script cho việc sửa code làm được (đổi tên app, tạo màn hình, đổi token ở ba file): làm thẳng trong code. Script chỉ cho việc máy làm, người không làm: build, sinh binding, chụp ảnh.
8. **Quyết định đổi → sửa đúng dòng cũ** trong `docs/DECISIONS.md`, không để hai luật mâu thuẫn.

Chi tiết và lỗi thật đằng sau từng mục: skill `working-method`, `ui-design`, `ui-architecture`, `ui-review` (`.claude/skills/`).

## Nguyên tắc code

1. **Sửa ở tầng sở hữu thay đổi** (bảng "Muốn đổi… thì sửa ở đâu" trong ARCHITECTURE). Lỗi hiển thị lặp ở nhiều nơi → sửa component hoặc token, không vá màn hình.
2. **Màn hình chỉ ghép component.** Thiếu kiểu → thêm/sửa component + gallery. Khoảng cách chỉ từ `layout::*`.
3. **Logic có test, giao diện có ảnh.** Quyết định nằm trong `model.rs` / `commands.rs` (unit test); trạng thái nhìn thấy nằm trong `<screen>/scenarios.rs` (ảnh, cả hai theme).
4. **Một giá trị, ba nền tảng, cùng tên**: token (`tokens.rs`, `DesignTokens.swift`, `DesignTokens.kt`), icon (`crates/ui/assets/icons`, `res/drawable/ic_*`, `Assets.xcassets/Icons`), tên/id app (`project.rs`, `project.yml`, `build.gradle.kts` + `strings.xml`). Đổi một chỗ thì đổi cả ba trong cùng commit.
5. Chỉ binding là sinh ra (`scripts/gen-bindings.sh` → `apps/ios/Generated/*`, `app_ffi.kt`): không sửa tay.
6. Copy tiếng Việt. Sáng và tối luôn cùng được xem.

## Vòng làm việc

```bash
# 1. sửa
# 2. logic + tương tác
cargo test --workspace
# 3. giao diện: chụp rồi MỞ ẢNH ra xem
python3 -I tools/snap.py                      # mọi scenario + gallery, sáng + tối → target/snapshots/
python3 -I tools/snap.py default --theme dark # chỉ một
python3 -I tools/snap.py --compare DIR        # đổi cấu trúc mà giao diện phải giữ nguyên: so từng pixel
# 4. trước khi commit
scripts/test-all.sh
```

Cách nhìn một ảnh (chi tiết: skill `ui-review`):
1. Ba giây đầu: mắt đi đâu trước? Cái gì chói, lệch, thừa, khó hiểu? Cái gì đã tốt (giữ nguyên)?
2. Gọi tên từng điểm: ở đâu, vì sao chưa tốt (so với `docs/DESIGN.md`, với nền tảng kia, với ảnh trước).
3. Nghĩ gốc → sửa ở component/token → chụp lại, nhìn chỗ đó và cả màn hình.
4. Mắt không chắc (lệch 1–2px, màu gần nhau) mới đo, và đo đúng chỗ đó.

Luồng chính (gõ, tick, xoá, hoàn tác, mở lại): chạy app thật, `cargo run -p app_desktop -- --data /tmp/thu.json`. Lỗi tương tác → viết test tái hiện trong `apps/desktop/src/todo/view_tests.rs` **trước**, thấy nó đỏ, rồi mới sửa.

Thêm trạng thái để xem = một mục trong `apps/desktop/src/<screen>/scenarios.rs`.
Thêm lệnh = một mục trong `apps/desktop/src/commands.rs` (+ nhánh `run`, + `bind_keys` nếu có phím).
Màn hình mới = thư mục như `todo/` (model, view, scenarios) + một `Route` trong `app.rs` (xem ARCHITECTURE).
Motion: `DISPLAY=:99 python3 -I tools/capture-motion.py out.gif "click 1" "sleep 0.5"` rồi xem từng khung.

## Một tính năng mới

1. Spec: `spec/screens/*.md` (hành vi, phím, motion, co giãn); thiết kế mới → `docs/DESIGN.md` trước.
2. Core + test → FFI → `scripts/gen-bindings.sh` → `scripts/test-kotlin-jvm.sh` nếu API đổi.
3. Desktop: model/commands + test → component (nếu cần) → view → scenario → chụp, nhìn (2 theme).
4. iOS / Android theo `AGENTS.md` của app; Android chụp được trên Linux (Robolectric), cũng mở ra nhìn.

## Môi trường cloud (Linux)

Làm được: core, FFI, desktop (build, test, test tương tác headless, Xvfb, chụp, GIF, chạy app thật với `--data`), Kotlin JVM; Android sau `scripts/setup-android-sdk.sh`: build APK debug, unit test, ảnh Robolectric sáng + tối (xem `apps/android/AGENTS.md`).
Không làm được: build iOS (cần macOS); chạy app Android thật (không emulator) và `.so` Rust cho Android (cần NDK, chưa cài).
