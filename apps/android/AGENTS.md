# Android (Compose) — quy tắc (rút gọn từ Element X Android)

- Module `core`: chứa binding sinh ra + `jniLibs` + **lớp bọc duy nhất** chạm vào `dev.starter.core.*` sinh ra (vd. `RustTodoRepository`). App chỉ thấy interface (`TodoRepository`) và model Kotlin (`Todo`).
  - Gọi FFI trong `withContext(io)` + bắt lỗi → `Result`.
  - Listener → `callbackFlow { ... awaitClose { handle.cancel(); handle.destroy() } }`.
  - Gọi `destroy()`/`close()` cho object FFI sống lâu.
- Màn hình `app/.../<feature>/`: `<X>State.kt` (State + Event), `<X>Presenter.kt` (`@Composable fun present(): State`), `<X>View.kt` (stateless, nhận `state`, chỉ ghép component).

## Design system (`app/.../designsystem/`, theo `docs/DESIGN.md` + `docs/BRAND.md`)

- `DesignTokens.kt` **sinh ra** từ `design/tokens.json` (`scripts/gen-tokens.py`), không sửa tay: `AppColors` (vai trò màu), `LightColors`/`DarkColors`, `AppTypescale`, `AppRadius`, `AppLayout`, `AppMotion`.
- `DesignSystem.kt`: `AppTheme(darkTheme = isSystemInDarkTheme())` — sáng/tối theo hệ thống, font Be Vietnam Pro (`res/font/be_vietnam_pro_*`), map vai trò sang Material 3 (`primary` = `accent`, `surface`, `outline` = `border`, `error` = `danger`…) để component M3 có sẵn khớp màu. Đọc qua `AppTheme.colors` / `AppTheme.type` / `AppTheme.reduceMotion`.
- Component nhận ý nghĩa (checked, focused, error, selected), không nhận màu: `RoundCheckbox` (xong = `done` + ✓ `onDone`), `BrandMark` (chấm xong = logo; `identity = true` → chanh `brand`/`onBrand`), `PrimaryButton`, `GhostButton`, `ComposerField` (viên thuốc nổi ở đáy), `InlineTextField` (sửa tên), `FieldError`, `ListChip`, `ProgressRing` (bánh `done` trong viền `control`, không phải vòng quay), `GroupHeader`, `EmptyState` (`celebrate`), `AppDropdownMenu`/`AppMenuItem`, `AppSnackbarHost`.
- Icon: chỉ dùng bộ icon xong `res/drawable/ic_*.xml` (sinh bởi `scripts/gen-icons.py` từ `design/icons`, không sửa tay) qua `AppIcon(R.drawable.ic_…)`. Nét vẽ nằm sẵn trong vector cho `AppIconSpec.size` (1.5dp ở 16dp) — giữ cỡ mặc định; checkbox dùng `ic_check_bold` ở `AppIconSpec.checkSize`. Không dùng Material Icons.
- Thương hiệu **xong**: tên app `xong` (`strings.xml`), icon launcher thích ứng `mipmap-anydpi-v26/ic_launcher*.xml` (nền mực, chấm chanh 52%, ✓ 60%) theo `design/brand/app-icon.svg`. Chanh chỉ làm nền, không bao giờ là chữ/viền trên nền sáng. Hành động vuốt: `starFill` / `dangerFill` + `onFill`.
- Keyline chạm: `TouchLayout` — chữ luôn ở 56dp từ mép tấm nội dung (4 + vùng chạm 48 + 4); vùng chạm ≥ 48dp.
- Thiếu kiểu → thêm/sửa component ở đây, không tô màu trong màn hình. Không viền hàng/nhóm; chiều sâu bằng tông màu, bóng chỉ cho lớp nổi.

## Màn hình danh sách (Mobile trong bảng UX của DESIGN.md)

- `Scaffold` + `LargeTopAppBar` (tiêu đề = tên danh sách) · phụ đề + bánh tiến độ · chip bộ lọc · `LazyColumn` trên `surface` (`Modifier.animateItem()`).
- Chạm checkbox = tick; chạm tên = sửa tại chỗ (IME Done lưu, Back huỷ, rời ô = giữ nếu hợp lệ); nhấn giữ = menu; vuốt phải = gắn sao, vuốt trái = xoá → snackbar "Hoàn tác" (presenter giữ thời gian 5s).
- Motion: `AppMotion.*` + `AppEasing`/`appTween`/`appSpring`; giảm chuyển động (animator scale = 0) → chỉ fade 100ms, tiến độ không animate. Việc vừa tick đứng yên ~640ms (settle) rồi mới vào nhóm "Đã xong".
- Copy theo giọng văn `docs/BRAND.md`, khớp desktop (`apps/desktop/src/todo/model.rs`): phụ đề "Còn 3 việc · xong 1", ô nhập "Việc gì tiếp theo?". "Đang làm" trống vì đã xong hết → ăn mừng bằng chấm xong (`TodoListState.celebrates`, có test).
- Mỗi View có `@Preview` có dữ liệu + trống, sáng + tối.

## Test

- Fake (không mockk) + Molecule + Turbine cho Presenter (`app/src/test`).
- Kiểm tra lớp Kotlin core trên Linux không cần Android SDK: `scripts/test-kotlin-jvm.sh`.
