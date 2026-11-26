---
name: ui-architecture
description: Cấu trúc code cho dự án có giao diện (desktop, mobile, web) để phát triển được lâu dài và để agent tự test, chụp ảnh, đánh giá được. Gồm token một nguồn sinh code, theme riêng tư, component theo ý nghĩa, primitive bố cục, màn hình tách thành model thuần có test và view chỉ ghép, bảng lệnh, scenario cùng gallery và công cụ chụp, và bộ tài liệu tối thiểu. Dùng khi tạo dự án mới hoặc starter, khi refactor vì code "khó phát triển", khi thêm màn hình hay tính năng, khi lỗi giao diện cứ lặp lại sau nhiều lần sửa, hoặc khi người dùng hỏi kiến trúc và thư mục nên tổ chức thế nào.
---

# Kiến trúc giao diện

Hai mục tiêu: **cách làm sai khó viết ra được**, và **mọi trạng thái đều xem được bằng một lệnh**.

## Các lớp

```
design/tokens.json ─ script sinh ─► token cho từng nền tảng (không sửa tay)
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
- File sinh ra ghi rõ "không sửa tay", kèm một script kiểm tra file sinh có bị cũ so với nguồn không.
- Không dùng checker regex để cấm pattern. Chỉ giữ những kiểm tra có tính toán: tương phản, font đủ ký tự, file sinh khớp nguồn.

## Để agent tự kiểm được

- App nhận cờ CLI: `--scenario <tên>`, `--gallery`, `--list`, `--theme light|dark`, `--size WxH`. Dữ liệu và thời gian cố định; khi chụp thì tắt chuyển động.
- Công cụ chụp ảnh:
  - chụp mọi scenario × mọi theme;
  - luôn build trước khi chụp;
  - chạy trong môi trường cô lập (ví dụ mỗi lần một Xvfb);
  - cắt ảnh theo vị trí thật của cửa sổ;
  - có `--compare` để xuất ảnh diff.
- Công cụ đo căn lề bằng số, đúng cho mọi theme (đo theo độ khác biệt so với màu nền).
- Model có unit test cho mọi quyết định: lọc, chọn, animate cái gì, chữ hiển thị.
- Một script `test-all` chạy toàn bộ kiểm tra trước khi commit.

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
| Desktop (GPUI) | sinh `tokens.rs` | crate `ui` | `--gallery` | Xvfb + script chụp |
| iOS (SwiftUI) | sinh `DesignTokens.swift` (màu động) | `DesignSystem.swift` | `#Preview` | swift-snapshot-testing (cần macOS) |
| Android (Compose) | sinh `DesignTokens.kt` | `designsystem/` | `@Preview` | Paparazzi hoặc Roborazzi (chạy trên JVM, không cần máy ảo) |
| Web | sinh CSS variables hoặc Tailwind config | `components/` | Storybook hoặc trang `/gallery` | Playwright screenshot |

Trên mobile: proxy hoặc repository bọc core → ViewModel hoặc Presenter (có test, có mock) → View không giữ state.

## Thêm một màn hình hoặc tính năng

1. Spec hành vi.
2. Core kèm test.
3. FFI và binding.
4. Model và lệnh, kèm test.
5. Component nếu còn thiếu, thêm vào gallery.
6. View.
7. Scenario cho các trạng thái chính: trống, nhiều, lỗi, cửa sổ hẹp.
8. Chụp cả hai theme và mở ảnh ra xem ở kích thước thật.
9. Cập nhật tài liệu.
