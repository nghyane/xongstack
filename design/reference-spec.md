# Đặc tả tham chiếu (EasyComix)

Nguồn: 2 ảnh chụp iOS, 1320×2868 @3x. Số đo lấy theo **màu phổ biến nhất của từng vùng, đủ RGB**, toạ độ ảnh gốc (không phải ảnh thu nhỏ). Trang trực quan: ảnh cắt tham chiếu đặt cạnh bản dựng lại.

`design/tokens.json > reference` giữ các số đo này; `scripts/check-reference.py` báo lỗi nếu token lệch.

## Đo được

| Vai trò | Giá trị | Ghi chú |
|---|---|---|
| Nền trang | `#000000` | phía trên có vệt sáng trung tính rất mờ (`#0B0B0C`–`#101012`) |
| Mặt (card, ô nhập, tag) | `#1C1C1E` | **phẳng**, trên = giữa = dưới |
| Viền mặt nổi | 1pt: trên `#272729` → hai bên `#1F1F21` → dưới `#161618` | dày đúng 3px @3x, đều suốt cạnh; ngoài viền là đen tuyền (không bóng) |
| Chip, nút icon (ghost) | nền trong suốt + hairline 1pt `#1F1F21` | |
| Tag ("Web link"…) | mặt `#1C1C1E`, **không viền** | |
| Chữ chính | `#F5F0E8` (kem ấm) | |
| Chữ phụ | `#898683` (xám ấm) | |
| Chữ mờ / placeholder | `#62605F` | dòng giới thiệu `#575553` |
| Chữ chip | `#7D7A76` | |
| Accent | `#D75931` (đất nung) | **chỉ** ở chữ "Comix" và icon tính năng |
| Bo góc | card 16pt · chip 8pt · tag 4pt · ô nhập capsule · nút tròn | |
| Kích thước | ô nhập cao 50pt · chip 35pt · nút tròn 44pt · tag 21pt · card 392×89pt | |
| Chữ | tiêu đề serif ~40pt thường · tên mục serif ~28pt · tiêu đề card ~17pt đậm · phụ đề ~15pt · dòng giới thiệu viết hoa, giãn rộng | |

## Suy ra (tham chiếu không có — ghi rõ để không nhầm là đo)

| Quyết định | Lý do |
|---|---|
| Chỉ chế độ tối | tham chiếu chỉ có tối |
| Nút chính: nền kem `#F5F0E8`, chữ đen; disabled → ghost + chữ mờ | tham chiếu không có nút chính; giữ accent cho thương hiệu |
| Trạng thái đơn sắc + accent: xong = dấu kem, sao và lỗi = accent | tham chiếu chỉ có 1 accent |
| Focus = viền 1pt đổi sang `#7D7A76`; lỗi = viền accent | cùng độ dày, không thêm hiệu ứng |
| Đường chia **bên trong** mặt = `#161618` (tông viền dưới) | hairline `#1F1F21` vô hình trên `#1C1C1E` (1.04:1) |
| Ghost **trên** mặt (nút disabled) = viền `#272729` | như trên |
| Hover = `#1F1F21` | tông hairline; chữ phụ vẫn đạt 4.5:1 |

## Vai trò màu (giữ đúng màu đo, giới hạn chỗ dùng để đạt WCAG)

| Màu | Được dùng cho | Không dùng cho |
|---|---|---|
| `textPrimary` | tiêu đề, chữ mục, nền nút chính | — |
| `textSecondary` | mọi chữ phụ mang thông tin (ngày, số đếm, việc đã xong) | — |
| `textTertiary` (2.7–3.4:1) | placeholder, disabled, trang trí | chữ mang thông tin |
| `control` | chữ chip, icon nút, vòng checkbox, viền focus | — |
| `accent` | chữ thương hiệu, icon tính năng, sao, chữ lỗi trên nền đen | nền, nút, focus, mục đang chọn |

## Giới hạn theo nền tảng

- **Desktop (GPUI):** không có letter-spacing → nhãn viết hoa chèn hair space (U+200A). Viền gradient vẽ bằng khung 1px (cùng pixel với một nét viền).
- **iOS:** list `insetGrouped` không cho vẽ viền 1pt quanh section → card danh sách có nền đúng nhưng **thiếu viền**. Cần thay bằng `LazyVStack` tự dựng nếu muốn khớp hoàn toàn (mất swipe actions của List).
- **iOS, Android:** chưa build/kiểm trên thiết bị trong môi trường tạo starter.
