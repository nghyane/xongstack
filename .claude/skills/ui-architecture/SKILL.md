---
name: ui-architecture
description: Cấu trúc code cho dự án có giao diện (desktop, mobile, web) để phát triển được lâu dài và để agent tự test, chụp ảnh, đánh giá được. Gồm token cùng tên trên mọi nền tảng, theme riêng tư, component theo ý nghĩa, primitive bố cục, màn hình tách thành model thuần có test và view chỉ ghép, bảng lệnh, scenario cùng gallery và một lệnh chụp ảnh, bộ tài liệu tối thiểu, và giữ codebase sạch như dự án thật (không script cho việc sửa code làm được). Dùng khi tạo dự án mới hoặc starter, khi refactor vì code "khó phát triển", khi thêm màn hình hay tính năng, khi lỗi giao diện cứ lặp lại sau nhiều lần sửa, hoặc khi người dùng hỏi kiến trúc và thư mục nên tổ chức thế nào.
---

# Kiến trúc giao diện

Ba mục tiêu: **cách làm sai khó viết ra được**, **mọi trạng thái đều xem được bằng một lệnh**, và **codebase sạch như một dự án thật**.

## Các lớp

```
token           cùng tên, cùng giá trị ở mỗi nền tảng (một file nhỏ mỗi nơi)
core            state + rule nghiệp vụ; không biết UI; có test
design system   theme (riêng tư) → component (công khai) → gallery
màn hình        model: quyết định, không dùng kiểu UI, có test
                view: nối dữ liệu, focus, timer; chỉ ghép component
lệnh            một bảng: nhãn, icon, phím, khi nào dùng được;
                phím, menu, nút, bảng lệnh đều gọi một hàm run(Command)
scenario        trạng thái đặt tên, dữ liệu cố định, để chụp ảnh
```

Mỗi lớp chỉ phụ thuộc lớp dưới nó. Mỗi loại thay đổi có một tầng sở hữu. Bảng "muốn đổi X thì sửa ở đâu" nằm trong `docs/ARCHITECTURE.md`.

## Làm cho cách sai khó xảy ra

- Màn hình **không import được** màu hay cỡ: theme là module riêng tư. Thiếu kiểu hiển thị thì thêm biến thể cho component.
- Khoảng cách chỉ lấy từ token `layout`. Mọi hàng dựng bằng một primitive, ví dụ `line(height, leading)` = `[pad][cột icon][gap] chữ`, nên chữ luôn nằm trên cùng keyline.
- Viền của lớp nổi vẽ bằng bóng để không chiếm chỗ. Widget ngoài tự thêm padding thì triệt tiêu ngay trong component.
- Không dùng checker để cấm pattern: đổi cấu trúc để pattern sai không viết ra được.

## Codebase sạch: script chỉ cho việc máy làm

Agent viết và sửa code tốt. Việc gì sửa code làm được thì sửa thẳng, đừng viết script cho nó: đổi tên app, tạo màn hình mới theo mẫu, đổi một token ở ba file, thêm icon. Script chỉ dành cho việc máy làm mà người không làm: build cho mobile, sinh binding FFI, cài SDK, chụp ảnh.
- Sinh code chỉ khi có công cụ chuẩn của hệ sinh thái (uniffi bindgen). Còn lại để giá trị trong file nguồn bình thường, cùng tên trên mọi nền tảng, đổi cùng một commit.
- Không viết test cho script, không viết công cụ đo chung cho giao diện. Cần một trong hai thứ đó tức là đang dựng máy móc thay cho phán đoán.
> Lỗi đã gặp: một starter có 20 script, gồm sinh token, icon, tài sản thương hiệu, tên/id, khung màn hình; đo keyline, đo bề mặt, kiểm tương phản; và hai script chỉ để test script khác. Người dùng nhận xét: dự án thật không có kiểu script này. Bỏ còn 8; codebase dễ đọc hơn, và không mất lỗi nào đáng kể, vì lỗi thật được bắt bằng nhìn ảnh và dùng app.

## Để agent tự kiểm được

- App nhận cờ CLI: `--scenario <tên>`, `--gallery`, `--list`, `--theme light|dark`, `--size WxH`. Dữ liệu và thời gian cố định; khi chụp thì tắt chuyển động.
- Một lệnh chụp mọi scenario × mọi theme (luôn build trước, môi trường cô lập, cắt đúng cửa sổ), để **mở ảnh ra nhìn**. Có thêm so pixel cho lúc đổi cấu trúc mà giao diện phải giữ nguyên.
- Model có unit test cho mọi quyết định: lọc, chọn, animate cái gì, chữ hiển thị. Phím và focus có test tương tác chạy view thật.
- Một lệnh `test-all` chạy các test tự động trước khi commit. Giao diện thì đánh giá bằng mắt (skill `ui-review`).

## Bộ tài liệu: ngắn, không trùng nhau

| File | Chứa |
|---|---|
| `AGENTS.md` | Nguyên tắc, vòng làm việc, các lệnh |
| `docs/ARCHITECTURE.md` | Thư mục, các lớp, luồng dữ liệu, bảng "sửa ở đâu", giới hạn hiện tại |
| `docs/DESIGN.md` | Nguyên tắc, vai trò, keyline, danh mục component |
| `docs/DECISIONS.md` | Quyết định — lý do — sự cố. Quyết định đổi thì sửa đúng dòng đó |
| `spec/screens/*.md` | Hành vi từng màn hình |

## Theo nền tảng

| | Token | Design system | Gallery | Chụp ảnh tự động |
|---|---|---|---|---|
| Desktop (GPUI) | `tokens.rs` | crate `ui` | `--gallery` | Xvfb + một script chụp |
| iOS (SwiftUI) | `DesignTokens.swift` (màu động) | `DesignSystem.swift` | `#Preview` | swift-snapshot-testing (cần macOS) |
| Android (Compose) | `DesignTokens.kt` | `designsystem/` | `@Preview` | Roborazzi hoặc Paparazzi (JVM, không cần máy ảo) |
| Web | CSS variables | `components/` | Storybook hoặc trang `/gallery` | Playwright screenshot |

Trên mobile: proxy hoặc repository bọc core → ViewModel hoặc Presenter (có test, có mock) → View không giữ state.

## Thêm một màn hình hoặc tính năng

1. Spec hành vi.
2. Core kèm test.
3. FFI và binding.
4. Model và lệnh, kèm test.
5. Component nếu còn thiếu, thêm vào gallery.
6. View.
7. Scenario cho các trạng thái chính: trống, nhiều, lỗi, cửa sổ hẹp.
8. Chụp cả hai theme, mở ảnh ra nhìn và nghĩ (skill `ui-review`); chạy thử luồng chính trong app thật.
9. Cập nhật tài liệu.
