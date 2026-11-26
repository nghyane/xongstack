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
   - Checkbox tròn 20px: chưa xong = viền `borderStrong`; xong = nền `success` + icon check màu `onSuccess` (trắng ở chế độ sáng, tối ở chế độ tối).
   - Tiêu đề `body`; xong → gạch ngang + `textTertiary`.
   - Sao: luôn hiện nếu `important` (màu `star`), còn lại chỉ hiện khi hover (desktop).
   - Xoá: icon trash, chỉ hiện khi hover (desktop) / swipe (mobile), hover màu `danger`.
4. **Empty state**: icon trong vòng tròn `accentSoft`, tiêu đề `title`, mô tả `caption` theo từng bộ lọc.
5. **Footer card**: "Xoá việc đã xong" (ẩn khi không có việc xong) + "Thêm việc mẫu" (gọi async import).

## Hành vi
- **Xoá có hoàn tác**: xoá 1 việc hoặc "Xoá việc đã xong" → toast `Đã xoá “…” · Hoàn tác` ở đáy, tự đóng sau 5s. Hoàn tác đưa item về đúng vị trí cũ (core: `remove`/`clear_completed` trả `Removal`, `restore`). Không hỏi xác nhận.
- **Việc đã xong**: trong "Tất cả" và "Quan trọng", việc xong gom xuống nhóm `ĐÃ XONG · n` thu gọn được. Việc vừa tick **đứng yên tại chỗ ~640ms** (settle) rồi mới chuyển nhóm, để người dùng thấy phản hồi.
- **Ô nhập**: viền + vòng focus màu accent khi focus; lỗi xoá ngay khi gõ lại; nút "Thêm" mờ và không bấm được khi ô trống.
- **Hành động ẩn** (sao, xoá trên desktop): chỉ *render* khi hover/chọn — không để vùng bấm vô hình. Sao đã gắn luôn hiện, dạng **tô đặc** (không chỉ đổi màu).
- "Thêm việc mẫu" chỉ có ở bản debug.

## Bàn phím (desktop)
| Phím | Ngữ cảnh | Hành động |
|---|---|---|
| ↑/↓, k/j | danh sách | chọn hàng (thanh accent bên trái) |
| Space / Enter | danh sách | tick / bỏ tick |
| S | danh sách | gắn / bỏ sao |
| Delete / Backspace | danh sách | xoá (có hoàn tác) |
| N, Ctrl/Cmd+N | mọi nơi | focus ô nhập |
| Esc, ↓ | ô nhập | về danh sách |
| Ctrl/Cmd+Z | ngoài ô nhập | hoàn tác xoá |

## Co giãn (desktop)
- Kích thước tối thiểu 640×520.
- < 900px: sidebar thu thành cột icon 64px (tooltip có tên + số đếm).
- < 760px: thanh tiến độ xuống dòng dưới tiêu đề.

## Motion (token `motion` trong tokens.json)
| Sự kiện | Hiệu ứng |
|---|---|
| Tick xong | nền checkbox fade (base, standard) + dấu ✓ pop (spring); chữ chuyển sang tertiary |
| Gắn sao | sao pop (spring) |
| Thêm việc / hoàn tác | hàng fade + trượt lên 8px (slow, decelerate) |
| Xoá | mờ trong nửa đầu, thu chiều cao suốt thời gian (base, **standard**) → rồi mới commit vào core |
| Tiến độ | tween độ rộng (slow); không animate khi giảm chuyển động |
| Đổi bộ lọc | crossfade danh sách (fast) |
| Toast | fade + trượt 12px (base, decelerate) |
| Giảm chuyển động | bỏ transform/scale/height, chỉ fade 100ms (desktop: `APP_REDUCE_MOTION=1`; iOS: Reduce Motion; Android: animator scale = 0) |

## Accessibility
- Mọi cặp màu chữ/nền đạt WCAG AA, được kiểm tự động (`scripts/check-contrast.py`).
- Trạng thái không chỉ dựa vào màu (sao tô đặc, checkbox có dấu ✓, gạch ngang).
- Mobile: vùng chạm ≥ 44pt/dp; nhãn accessibility cho checkbox, sao, xoá.

## Chiều sâu (style "tactile")
| Thành phần | Mức | iOS 26+ |
|---|---|---|
| Nền màn hình | backdrop: glow mờ góc trên + sheen | `DSBackdrop` |
| Ô nhập (viên thuốc) | raised; focus: viền accent + vòng 3px | raised |
| Nút "Thêm" | accent_raised: gradient sáng, rim light, glow màu | `.glassProminent` |
| Chip bộ lọc / mục sidebar đang chọn | raised | Liquid Glass (tint khi chọn) |
| Card danh sách | raised (hàng bên trong phẳng) | raised |
| Thanh tiến độ | rãnh lõm (inner shadow) + fill gradient | `ProgressView` |
| Toast | floating | Liquid Glass |
| Tiêu đề, tên app | serif display (Playfair / New York) | serif hệ thống |
| Đường chia giữa các hàng | khắc chìm, thụt thẳng hàng chữ | separator hệ thống, màu khắc chìm |
| Nhóm "Đã xong", footer | cùng mặt với card, ngăn bằng đường khắc thụt 16 | section |
| Sidebar \| nội dung | mép khắc dọc | — |
| Chip bộ lọc (Android) | rãnh lõm, chip đang chọn nổi lên | Liquid Glass |
| Focus | glow mềm bên ngoài (blur 10–12), mép giữ nguyên | như desktop |
| Nút disabled | lõm (`recessed` + well), chữ tertiary, không glow | như desktop |

## Ngôn ngữ
Giao diện tiếng Việt (Inter hỗ trợ đầy đủ dấu tiếng Việt).
