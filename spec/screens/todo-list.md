# Màn hình: Danh sách công việc (Todo list)

Spec chung cho cả 3 nền tảng. Agent hiện thực UI phải đọc file này và `design/tokens.json`.

## Dữ liệu (từ core)
- `TodoStore.subscribe()` → snapshot + diff. Mỗi item: `id`, `title`, `done`, `important`.
- Hành động: `add(title)`, `toggle(id)`, `toggle_important(id)`, `remove(id)`, `clear_completed()`, `import_samples(n)` (async).
- Lỗi validate từ core (`EmptyTitle`, `TitleTooLong`) hiển thị dưới ô nhập, màu `danger`.

## Bộ lọc (smart lists) — thuần UI, không đổi core
| Key | Nhãn | Icon | Điều kiện |
|---|---|---|---|
| all | Tất cả | inbox | mọi item |
| active | Đang làm | circle | `!done` |
| important | Quan trọng | star | `important` |
| completed | Đã xong | circle-check | `done` |

Mỗi mục có badge đếm số lượng.

## Bố cục
- **Desktop (≥ 900px)**: sidebar 248px (logo, smart lists, nút đổi giao diện sáng/tối, phiên bản core) + vùng nội dung, rộng tối đa 760px, canh giữa.
- **Mobile**: navigation title lớn = tên bộ lọc; bộ lọc là segmented control / chip ở trên danh sách.

## Thành phần
1. **Header**: overline ngày hiện tại (`THỨ TƯ, 26 THÁNG 11`), tiêu đề display = tên bộ lọc, phụ đề `3 việc còn lại · 2 đã xong`, thanh tiến độ (accent, cao 6px, bo full) + phần trăm.
2. **Composer**: card `surface`, viền `border`, bo `lg`; icon `plus` (accent) + ô nhập không viền + nút primary "Thêm" kèm gợi ý phím ↵. Enter = thêm.
3. **Danh sách**: card `surface`, các hàng cao 52px, phân cách `border`.
   - Checkbox tròn 20px: chưa xong = viền `borderStrong`; xong = nền `success` + icon check trắng.
   - Tiêu đề `body`; xong → gạch ngang + `textTertiary`.
   - Sao: luôn hiện nếu `important` (màu `star`), còn lại chỉ hiện khi hover (desktop).
   - Xoá: icon trash, chỉ hiện khi hover (desktop) / swipe (mobile), hover màu `danger`.
4. **Empty state**: icon trong vòng tròn `accentSoft`, tiêu đề `title`, mô tả `caption` theo từng bộ lọc.
5. **Footer card**: "Xoá việc đã xong" (ẩn khi không có việc xong) + "Thêm việc mẫu" (gọi async import).

## Ngôn ngữ
Giao diện tiếng Việt (Inter hỗ trợ đầy đủ dấu tiếng Việt).
