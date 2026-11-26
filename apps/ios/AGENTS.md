# iOS (SwiftUI) — quy tắc (rút gọn từ Element X iOS)

- Project sinh bằng XcodeGen từ `project.yml`; không sửa `.xcodeproj`.
- Swift 6, mặc định `@MainActor`. Không dùng `@unchecked Sendable` trong code viết tay.
- **Không import/không dùng type sinh từ uniffi trong View/ViewModel** ngoài các record đơn giản (`TodoItem`). Mọi lời gọi Rust đi qua proxy:
  - `Services/<Feature>/<X>ServiceProxyProtocol.swift` (protocol) + `<X>ServiceProxy.swift` (thật) + `Mocks/<X>ServiceProxyMock.swift`.
  - Trả `Result<T, <X>ProxyError>`, map lỗi FFI sang lỗi app.
  - Listener: `SDKListener.onMainActor { ... }` (thêm extension cho mỗi callback interface mới) và **giữ `TaskHandle`**.
- Màn hình `Screens/<Name>/`: `<Name>ScreenModels.swift` (ViewState + ViewAction), `<Name>ScreenViewModel.swift` (`@Observable`, `send(_:)`), `View/<Name>Screen.swift`.
- View chỉ đọc `viewModel.state` và gọi `viewModel.send(...)`.
- Style qua `DS`: màu/motion/radius sinh trong `DesignTokens.swift` (không sửa tay), typography + component trong `DesignSystem.swift`. Animation qua `DS.Motion.standard/pop(reduceMotion:)`, luôn đọc `@Environment(\.accessibilityReduceMotion)`.
- Thao tác phá huỷ: proxy giữ token hoàn tác (`undoLastRemoval()`); ViewModel hiện toast 5s.
- Mỗi màn hình có `#Preview` sáng + tối dùng mock.
- Test: Swift Testing trong `UnitTests/`, dùng mock proxy (không cần Rust).
