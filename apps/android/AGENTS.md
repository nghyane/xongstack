# Android (Compose) — quy tắc (rút gọn từ Element X Android)

- Module `core`: chứa binding sinh ra + `jniLibs` + **lớp bọc duy nhất** chạm vào `dev.starter.core.*` sinh ra (vd. `RustTodoRepository`). App chỉ thấy interface (`TodoRepository`) và model Kotlin (`Todo`).
  - Thay đổi là lời gọi FFI đồng bộ trên luồng gọi (mỗi lần lưu một file JSON nhỏ) + bắt lỗi → `Result` (`TodoFailure.Storage` khi lưu lỗi; không nuốt `CancellationException`). Hàm `async` của uniffi tự treo, không cần `withContext`. Luồng diff thu trên `ioDispatcher`.
  - Listener: `subscribe` ngay trong constructor (luồng tạo, không trong coroutine) → `Channel` → coroutine áp diff vào `StateFlow`; `close()` huỷ `TaskHandle` rồi `destroy()` service (file được nhả ngay).
  - Gọi `destroy()`/`close()` cho object FFI sống lâu.
- Màn hình `app/.../<feature>/`: `<X>State.kt` (State + Event), `<X>Presenter.kt` (`@Composable fun present(): State`), `<X>View.kt` (stateless, nhận `state`, chỉ ghép component).
  - Lỗi: Presenter xử lý mọi `onFailure`. Lưu lỗi → toast cảnh báo `STORAGE_ERROR`; hoàn tác lỗi giữ Hoàn tác; không mở được file → toast `sticky` `OPEN_ERROR`. Không hiện chữ kỹ thuật. Fake: `failSaves = true`.
  - State giao diện sống qua xoay màn hình bằng `rememberSaveable`; trạng thái vuốt thì không (xem DECISIONS).

## Design system (`app/.../designsystem/`, theo `docs/DESIGN.md` + `docs/BRAND.md`)

- `DesignTokens.kt`: token cùng tên và giá trị với desktop `tokens.rs` và iOS `DesignTokens.swift` (đổi thì đổi cả ba): `AppColors` (vai trò màu), `LightColors`/`DarkColors`, `AppTypescale`, `AppRadius`, `AppLayout`, `AppMotion`.
- `DesignSystem.kt`: `AppTheme(darkTheme = isSystemInDarkTheme())` — sáng/tối theo hệ thống, font Be Vietnam Pro (`res/font/be_vietnam_pro_*`), map vai trò sang Material 3 (`primary` = `accent`, `surface`, `outline` = `border`, `error` = `danger`…) để component M3 có sẵn khớp màu. Đọc qua `AppTheme.colors` / `AppTheme.type` / `AppTheme.reduceMotion`.
- Component nhận ý nghĩa (checked, focused, error, selected), không nhận màu: `RoundCheckbox` (xong = `done` + ✓ `onDone`), `BrandMark` (chấm xong, màu `done`; chỉ ở ăn mừng), `PrimaryButton`, `GhostButton`, `ComposerField` (viên thuốc nổi ở đáy), `InlineTextField` (sửa tên), `FieldError`, `ListChip`, `ProgressRing` (bánh `done` trong viền `control`, không phải vòng quay), `GroupHeader`, `EmptyState` (`celebrate`), `AppDropdownMenu`/`AppMenuItem`, `AppSnackbarHost`.
- Icon: chỉ dùng bộ icon xong `res/drawable/ic_*.xml` (cùng hình, cùng nét với desktop và iOS) qua `AppIcon(R.drawable.ic_…)`. Nét vẽ nằm sẵn trong vector cho `AppIconSpec.size` (1.5dp ở 16dp) — giữ cỡ mặc định; checkbox dùng `ic_check_bold` ở `AppIconSpec.checkSize`. Không dùng Material Icons.
- Thương hiệu **xong**: tên app `xong` (`strings.xml`), icon launcher thích ứng `mipmap-anydpi-v26/ic_launcher*.xml`; nền và hình (`ic_launcher.xml`, `ic_launcher_foreground.xml`): nền ngọc, chấm trắng 52%, ✓ ngọc 60% (cùng `design/brand/app-icon.svg`). Hành động vuốt: `starFill` / `dangerFill` + `onFill`.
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
- Build + test thật trên Linux, không emulator, không `.so` Rust. Cài SDK một lần: `scripts/setup-android-sdk.sh` (→ `/opt/android-sdk`; Gradle đọc `ANDROID_HOME`, không commit `local.properties`). Gradle wrapper đã commit (`apps/android/gradlew`); JDK 21.
  - `cd apps/android && ./gradlew :app:testDebugUnitTest`: Presenter + ảnh render (không ghi file); `:app:assembleDebug`: APK.
  - Chụp: `./gradlew :app:testDebugUnitTest --tests '*ScreenshotTest' -Proborazzi.test.record=true` → `target/snapshots-android/<name>-<light|dark>.png` (Robolectric, không emulator), rồi **mở ảnh ra nhìn**. Máy 411×891dp, xhdpi: 1dp = 2px (chữ ở keyline 56dp = x 112).
- Thêm trạng thái để review = một `Scenario` trong `app/src/test/.../todolist/TodoListScreenshotTest.kt`, cùng tên scenario desktop khi cùng trạng thái. View stateless: dựng `TodoListState` trực tiếp, `eventSink = {}`.
- Test chạy với `Application` trơn: không test nào chạm FFI hay `TodoApplication.todoRepository` (không có thư viện Rust trên JVM).
