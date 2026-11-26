# Kiến trúc

## Các lớp

```
design/tokens.json ──gen-tokens.py──► tokens.rs · DesignTokens.swift · DesignTokens.kt
                                         │
crates/core ── logic, state ──────┐      ▼
     │                            │   crates/ui (design system desktop)
     │ crates/ffi (uniffi)        │      theme (riêng tư) → components (công khai) → gallery
     ▼                            ▼      │
apps/ios · apps/android      apps/desktop ◄┘
                               commands.rs    (mọi lệnh: nhãn, icon, phím, khi nào dùng được)
                               todo/model.rs  (quyết định của màn hình, không GPUI, có test)
                               todo/view.rs   (nối store/focus/timer + ghép component)
                               scenarios.rs   (trạng thái dựng sẵn để chụp)
```

Mỗi lớp chỉ phụ thuộc lớp dưới. Một thay đổi chạm **một** lớp nếu nó thuộc về lớp đó.

| Lớp | Chứa | Không chứa |
|---|---|---|
| `crates/core` | State, rule nghiệp vụ (validate tên, hoàn tác `Removal`), snapshot + `VectorDiff` | UI, FFI, async runtime |
| `crates/ffi` | Bọc mỏng: type mirror, map lỗi, `TaskHandle`, tokio | Logic |
| `design/tokens.json` | Vai trò màu cho **sáng và tối**, bóng lớp nổi, chữ, bo góc, keyline, motion, luật tương phản | — |
| `crates/ui/src/theme.rs` | `Theme` (global: chế độ System/Light/Dark, appearance, màu), vai trò chữ, `line()`, lớp nổi, vòng focus, motion. **Riêng tư** | Nội dung |
| `crates/ui/src/components/` | Component theo *ý nghĩa*: `Button::primary`, `ListRow`, `CommandPalette`… | Tham số màu/cỡ |
| `apps/desktop/src/commands.rs` | Bảng lệnh: nhãn theo trạng thái, icon, nhóm, phím, `enabled`, tìm không dấu | Cách vẽ |
| `apps/desktop/src/todo/model.rs` | Lọc, nhóm, chọn, sửa tên, animate gì, xoá/hoàn tác, copy | Kiểu GPUI, đồng hồ |
| `apps/desktop/src/todo/view.rs` | Nối store ↔ model ↔ cửa sổ; focus, timer, phím; ghép component | Style, rule |
| `apps/desktop/src/scenarios.rs` | Trạng thái đặt tên để chụp / review | — |

**Màn hình không thể tự vẽ màu**: `theme` là module riêng của `crates/ui`, màn hình chỉ thấy component. Thiếu kiểu hiển thị → thêm/sửa component, không style tại chỗ.

## Luồng dữ liệu (mọi nền tảng)

1. Màn hình `subscribe` → snapshot + stream diff, lấy nguyên tử.
2. Người dùng thao tác → **một lệnh** (`Command`) → method của core. UI không tự sửa danh sách.
3. Core phát diff → model xem diff **trước khi** áp để quyết định animate → áp → vẽ lại.
4. Việc cần thời gian (settle, commit sau animation xoá, tự đóng toast) là `Effect`/timer ở view.

Phím tắt, bảng lệnh (Ctrl K), menu chuột phải và nút đều gọi `TodoScreen::run(Command)` — một chỗ xử lý.

## Theme

`app_ui::init(ThemeMode)` cài theme; `attach_window` theo dõi sáng/tối của hệ điều hành; `set_theme_mode` đổi lúc chạy (lệnh "Giao diện …", nút ☀/☾ trên thanh trên). Component đọc `Theme::colors(cx)` khi vẽ, nên đổi theme là vẽ lại, không cần code riêng.

## Muốn đổi… thì sửa ở đâu

| Thay đổi | Sửa | Kiểm |
|---|---|---|
| Màu, bo góc, cỡ, khoảng cách, duration | `design/tokens.json` → `python3 -I scripts/gen-tokens.py` | `check-design.py`, `snap.py` |
| Thêm / đổi icon (cả 3 nền tảng) | `design/icons/icons.json` (+ SVG Lucide) → `python3 -I scripts/gen-icons.py` | `snap.py gallery` |
| Thêm một theme | thêm khối vào `tokens.json > theme` (cùng vai trò) + `Appearance` | `check-design.py` kiểm tương phản mọi theme |
| Một loại phần tử trông thế nào | `crates/ui/src/components/<x>.rs` | `snap.py gallery` + scenario |
| Loại phần tử mới | component + `gallery.rs` + bảng trong `docs/DESIGN.md` | `snap.py gallery` |
| Lệnh / phím tắt mới | `commands.rs` (một mục) + nhánh trong `TodoScreen::run` + `bind_keys` | `cargo test -p app_desktop` |
| Hành vi màn hình | `todo/model.rs` + test cùng file | `cargo test -p app_desktop` |
| Bố cục màn hình | `todo/view.rs` | `snap.py` |
| Rule nghiệp vụ | `crates/core` + test → FFI → 3 UI | `cargo test`, FFI smoke |
| Trạng thái cần review | một mục trong `scenarios::ALL` | `snap.py <tên>` |

## Thêm một màn hình (desktop)

```
apps/desktop/src/<screen>/
  mod.rs      re-export
  model.rs    <Screen>Model: apply_batch, hành động, dữ liệu để vẽ + #[cfg(test)]
  view.rs     <Screen>: Render — gọi model, chạy lệnh, ghép component
```
Thêm lệnh của màn hình vào `commands.rs` và scenario cho các trạng thái chính (trống, nhiều, lỗi, hẹp).

## iOS / Android

Cùng ba tầng theo pattern Element X, cùng token sinh ra:
- **iOS**: proxy (`Services/`) bọc FFI → `ViewModel` (`@Observable`, `send`) → View; style qua `DS` (`DesignTokens.swift` sinh ra, màu tự đổi sáng/tối) + `DesignSystem.swift`; `#Preview` sáng/tối đóng vai gallery.
- **Android**: `core` (repository bọc FFI) → `Presenter` (`present(): State`) → View stateless; `AppTheme` chọn `LightColors`/`DarkColors`; `@Preview` sáng/tối.

Hai app mobile chưa được build trong môi trường tạo starter (không có Xcode / Android SDK); lớp Kotlin core chạy test trên JVM.
