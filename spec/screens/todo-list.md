# Màn hình: Danh sách công việc (Todo list)

Spec chung cho cả 3 nền tảng. Cách vẽ từng phần: `docs/DESIGN.md` (component) và mục Style bên dưới.

## Dữ liệu (từ core)
- `TodoStore.subscribe()` → snapshot + diff. Mỗi item: `id`, `title`, `done`, `important`.
- Hành động: `add(title)`, `toggle(id)`, `toggle_important(id)`, `remove(id)`, `clear_completed()`, `import_samples(n)` (async).
- Lỗi validate từ core (`EmptyTitle`, `TitleTooLong`) hiển thị dưới ô nhập (chữ accent, viền ô nhập accent).

## Bộ lọc (smart lists) — thuần UI, không đổi core
| Key | Nhãn | Icon | Điều kiện |
|---|---|---|---|
| all | Tất cả | inbox | mọi item |
| active | Đang làm | circle | `!done` |
| important | Quan trọng | star | `important` |
| completed | Đã xong | circle-check | `done` |

Mỗi mục có badge đếm số lượng.

## Bố cục
- **Desktop (≥ 900px)**: sidebar 248px (logo, smart lists, phiên bản core) + vùng nội dung, rộng tối đa 760px, canh giữa.
- **Mobile**: navigation title lớn = tên bộ lọc; bộ lọc là segmented control / chip ở trên danh sách.

## Thành phần
1. **Header** (`PageHeader` + `Progress`): overline ngày (`THỨ NĂM, 26 THÁNG 11`), tiêu đề display = tên bộ lọc, phụ đề `3 việc còn lại · 2 đã xong`, thanh tiến độ + phần trăm.
2. **Composer** (`ComposerField` + `Button::primary`): icon `+`, ô nhập, nút "Thêm". Enter = thêm.
3. **Danh sách** (`Card` + `ListRow`): hàng cao 52px, đường chia thụt thẳng hàng chữ.
   - Checkbox tròn 20px: chưa xong = vòng 1pt `control`; xong = nền kem + dấu đen.
   - Tiêu đề `body`; xong → gạch ngang + `textSecondary`.
   - Sao: luôn hiện nếu `important` (tô đặc, accent), còn lại chỉ hiện khi hover/chọn (desktop).
   - Xoá: icon thùng rác, chỉ hiện khi hover/chọn (desktop) / vuốt (mobile).
4. **Empty state** (`EmptyState`): icon accent trong vòng ghost, tiêu đề, mô tả theo từng bộ lọc.
5. **Footer card** (`ListFooter`): "Xoá việc đã xong" (ẩn khi không có việc xong) + "Thêm việc mẫu" (chỉ bản debug).

## Hành vi
- **Xoá có hoàn tác**: xoá 1 việc hoặc "Xoá việc đã xong" → toast `Đã xoá “…” · Hoàn tác` ở đáy, tự đóng sau 5s. Hoàn tác đưa item về đúng vị trí cũ (core: `remove`/`clear_completed` trả `Removal`, `restore`). Không hỏi xác nhận.
- **Việc đã xong**: trong "Tất cả" và "Quan trọng", việc xong gom xuống nhóm `ĐÃ XONG · n` thu gọn được. Việc vừa tick **đứng yên tại chỗ ~640ms** (settle) rồi mới chuyển nhóm, để người dùng thấy phản hồi.
- **Ô nhập**: focus → viền 1pt `control`; lỗi xoá ngay khi gõ lại; ô trống → nút "Thêm" dạng ghost, không bấm được.
- **Hành động ẩn** (sao, xoá trên desktop): chỉ *render* khi hover/chọn — không để vùng bấm vô hình. Sao đã gắn luôn hiện, dạng **tô đặc** (không chỉ đổi màu).
- "Thêm việc mẫu" chỉ có ở bản debug.

## Bàn phím (desktop)
| Phím | Ngữ cảnh | Hành động |
|---|---|---|
| ↑/↓, k/j | danh sách | chọn hàng (thanh kem bên trái, viền card `control`) |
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
| Tick xong | nền checkbox fade (base, standard) + dấu ✓ pop (spring); chữ chuyển sang `textSecondary` |
| Gắn sao | sao pop (spring) |
| Thêm việc / hoàn tác | hàng fade + trượt lên 8px (slow, decelerate) |
| Xoá | mờ trong nửa đầu, thu chiều cao suốt thời gian (base, **standard**) → rồi mới commit vào core |
| Tiến độ | tween độ rộng (slow); không animate khi giảm chuyển động |
| Đổi bộ lọc | crossfade danh sách (fast) |
| Toast | fade + trượt 12px (base, decelerate) |
| Giảm chuyển động | bỏ transform/scale/height, chỉ fade 100ms (desktop: `APP_REDUCE_MOTION=1`; iOS: Reduce Motion; Android: animator scale = 0) |

## Trạng thái để review (desktop `scenarios.rs`)
default · empty · many · long-titles · completed-collapsed · filter-important · filter-active-empty · typing · error · toast · keyboard · narrow · minimum — chụp bằng `tools/snap.py`.

## Accessibility
- Mọi cặp màu chữ/nền đạt WCAG AA, kiểm tự động (`scripts/check-design.py`).
- Trạng thái không chỉ dựa vào màu (sao tô đặc, checkbox có dấu ✓, gạch ngang).
- Mobile: vùng chạm ≥ 44pt/dp; nhãn accessibility cho checkbox, sao, xoá.

## Style (theo `design/reference-spec.md`)
Chỉ chế độ tối. Nền đen + vệt sáng trung tính mờ phía trên.

| Thành phần | Cách vẽ |
|---|---|
| Ô nhập | capsule cao 50, mặt `#1C1C1E` + viền 1pt gradient; icon `+` màu `control`; focus → viền `control`, lỗi → viền accent + chữ lỗi accent dưới ô |
| Nút "Thêm" | nền kem, chữ đen; ô trống → ghost (viền `strokeTop`) + chữ mờ |
| Card danh sách, toast | mặt + viền 1pt gradient, card bo 16, toast capsule |
| Đường chia hàng | 1pt `strokeBottom`, thụt thẳng hàng chữ (48 desktop / 52 Android); giữa các phần thụt 16 |
| Checkbox | vòng 1pt `control`; xong → nền kem + dấu đen |
| Việc đã xong | chữ `textSecondary` + gạch ngang |
| Sao | gắn → sao đặc accent; chưa → viền `control` (chỉ hiện khi hover/chọn) |
| Mục sidebar / chip bộ lọc | chọn → mặt + hairline, chữ kem; chưa → chữ `textSecondary`/`control`; chip bo 8, cao 35 |
| Tên app | serif: "Việc" kem + "cần làm" accent (như "Easy" + "Comix") |
| Tiêu đề | serif 40 thường; nhãn ngày / "ĐÃ XONG" viết hoa giãn rộng, `textSecondary` |
| Thanh tiến độ | track hairline cao 4, fill kem |
| Cấm | bóng, glow, gradient fill, accent làm nền/nút/focus |

## Ngôn ngữ
Giao diện tiếng Việt (Inter, Playfair hỗ trợ đầy đủ dấu tiếng Việt).
