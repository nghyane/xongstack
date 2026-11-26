# Kiến trúc

## Các lớp

```
design/tokens.json ──gen-tokens.py──► tokens.rs · DesignTokens.swift · DesignTokens.kt
                                         │
crates/core ── logic, state ──────┐      ▼
     │                            │   crates/ui (desktop design system)
     │ crates/ffi (uniffi)        │      theme (riêng tư) → components (công khai) → gallery
     ▼                            ▼      │
apps/ios · apps/android      apps/desktop ◄┘
                               todo/model.rs  (quyết định, không GPUI, có test)
                               todo/view.rs   (ghép component)
                               scenarios.rs   (trạng thái dựng sẵn để chụp)
```

Mỗi lớp chỉ phụ thuộc lớp dưới. Một thay đổi chỉ chạm **một** lớp nếu nó thuộc về lớp đó.

| Lớp | Chứa | Không chứa |
|---|---|---|
| `crates/core` | State, rule nghiệp vụ, validate, hoàn tác (`Removal`), snapshot + `VectorDiff` | UI, FFI, async runtime |
| `crates/ffi` | Bọc mỏng: type mirror, map lỗi, `TaskHandle`, tokio | Logic |
| `design/tokens.json` | Màu, vai trò màu, chữ, bo góc, kích thước, motion, số đo tham chiếu | — |
| `crates/ui/src/theme.rs` | Cách vẽ: palette, viền 1pt gradient, thang chữ, easing. **Riêng tư** | Nội dung, copy |
| `crates/ui/src/components/` | Component theo *ý nghĩa*: `Button::primary`, `ListRow`, `Toast`… | Tham số màu/cỡ |
| `apps/desktop/src/todo/model.rs` | Mọi quyết định của màn hình: lọc, nhóm, chọn, animate gì, xoá/hoàn tác, copy | Kiểu GPUI, đồng hồ |
| `apps/desktop/src/todo/view.rs` | Nối store ↔ model ↔ cửa sổ; timer; ghép component | Style, rule |
| `apps/desktop/src/scenarios.rs` | Trạng thái đặt tên để chụp ảnh / review | — |

**Màn hình không thể tự vẽ màu**: `theme` là module riêng của `crates/ui`, màn hình chỉ thấy component. Thiếu kiểu hiển thị → thêm/sửa component, không style tại chỗ. Đây là cơ chế, không phải quy ước cần nhắc.

## Luồng dữ liệu (mọi nền tảng)

1. Màn hình `subscribe` → snapshot đầy đủ + stream diff (lấy nguyên tử, không mất diff).
2. Người dùng thao tác → gọi method của core. UI không tự sửa danh sách.
3. Core phát diff → model xem diff **trước khi** áp để quyết định animate gì → áp → vẽ lại.
4. Việc cần thời gian (settle, commit sau animation xoá, tự đóng toast) là `Effect`/timer ở view; model không có đồng hồ.

## Muốn đổi… thì sửa ở đâu

| Thay đổi | Sửa | Kiểm |
|---|---|---|
| Màu, bo góc, cỡ, duration | `design/tokens.json` → `python3 -I scripts/gen-tokens.py` | `check-design.py`, `snap.py` |
| Cách một loại phần tử trông (vd. mọi hàng) | `crates/ui/src/components/<x>.rs` | `snap.py gallery` + các scenario |
| Thêm loại phần tử mới | component mới + thêm vào `gallery.rs` + `docs/DESIGN.md` | `snap.py gallery` |
| Hành vi màn hình (lọc, chọn, khi nào animate, copy) | `todo/model.rs` + test cùng file | `cargo test -p app_desktop` |
| Bố cục màn hình / thứ tự component | `todo/view.rs` | `snap.py` |
| Rule nghiệp vụ (validate, hoàn tác) | `crates/core` + test → FFI → 3 UI | `cargo test`, FFI smoke |
| Trạng thái cần review | thêm một mục vào `scenarios::ALL` | `snap.py <tên>` |
| Phím tắt | `todo/view.rs::bind_keys` + spec | chạy thật |

## Thêm một màn hình (desktop)

```
apps/desktop/src/<screen>/
  mod.rs      re-export
  model.rs    struct <Screen>Model: apply_batch, actions, header()/entries()/footer() + #[cfg(test)]
  view.rs     struct <Screen>: Render — chỉ gọi model và component
```
Thêm scenario cho các trạng thái chính (trống, nhiều, lỗi, hẹp). Không có scenario = không ai thấy trạng thái đó.

## iOS / Android

Cùng ba tầng, theo pattern Element X:
- **iOS**: proxy (`Services/`) bọc FFI → `ViewModel` (`@Observable`, `send`) → View; style qua `DS` (`DesignTokens.swift` sinh ra + `DesignSystem.swift`); `#Preview` đóng vai gallery/scenario.
- **Android**: `core` module (repository bọc FFI) → `Presenter` (`present(): State`) → View stateless; style qua `AppTheme` + `DesignTokens.kt`; `@Preview` đóng vai gallery/scenario.

Chưa làm: tách component mobile thành thư viện riêng như `crates/ui` (danh mục giống `docs/DESIGN.md`). Hai app chưa được build trong môi trường tạo starter.
