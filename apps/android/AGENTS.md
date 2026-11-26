# Android (Compose) — quy tắc (rút gọn từ Element X Android)

- Module `core`: chứa binding sinh ra + `jniLibs` + **lớp bọc duy nhất** chạm vào `dev.starter.core.*` sinh ra (vd. `RustTodoRepository`). App chỉ thấy interface (`TodoRepository`) và model Kotlin (`Todo`).
  - Gọi FFI trong `withContext(io)` + bắt lỗi → `Result`.
  - Listener → `callbackFlow { ... awaitClose { handle.cancel(); handle.destroy() } }`.
  - Gọi `destroy()`/`close()` cho object FFI sống lâu.
- Màn hình `app/.../<feature>/`: `<X>State.kt` (State + Event), `<X>Presenter.kt` (`@Composable fun present(): State`), `<X>View.kt` (stateless, nhận `state`).
- Style qua `AppTheme.colors` / `AppTheme.type`; màu/motion/radius sinh trong `DesignTokens.kt` (không sửa tay); font Inter trong `res/font`.
- Motion: `AppMotion.*` cho duration; danh sách dùng `LazyColumn` + `Modifier.animateItem()`; kiểm `AppTheme.reduceMotion` trước mọi transform/spring.
- Xoá bằng vuốt (`SwipeToDismissBox`) + toast hoàn tác; chạm vào hàng không tick (tránh bấm nhầm), chỉ checkbox mới tick. Vùng chạm ≥ 44dp.
- Mỗi View có `@Preview` sáng + tối.
- Test: Fake (không mockk) + Molecule + Turbine cho Presenter.
- Kiểm tra lớp Kotlin trên Linux không cần Android SDK: `scripts/test-kotlin-jvm.sh`.
