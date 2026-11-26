# Màn hình: Danh sách công việc (xong)

Copy theo giọng văn trong `docs/BRAND.md`.

Spec hành vi chung cho cả 3 nền tảng. Cách vẽ: `docs/DESIGN.md`. Trạng thái để review (desktop): `apps/desktop/src/todo/scenarios.rs`.

## Dữ liệu (từ core)
- `TodoStore.subscribe()` → snapshot + diff. Mỗi việc: `id`, `title`, `done`, `important`.
- Hành động: `add`, `toggle`, `toggle_important`, `rename`, `remove`, `clear_completed`, `restore`, `import_samples` (async).
- Lỗi validate (`EmptyTitle`, `TitleTooLong`) — cùng một luật cho thêm và sửa tên — hiện dưới ô đang nhập, chữ `danger`.

## Lưu
- Danh sách được lưu sau **mỗi** thay đổi (core, `JsonFile`): desktop ở thư mục dữ liệu người dùng (`<data dir>/<appId>/todos.json`, đổi bằng `--data`), iOS ở Application Support, Android ở `filesDir`.
- Core lưu **trước** rồi mới đổi danh sách: lưu lỗi thì không gì thay đổi và màn hình báo "Chưa lưu được thay đổi. Thử lại nhé." (toast, icon cảnh báo — thùng rác chỉ dành cho "đã xoá"). Xoá lỗi: hàng hiện lại. Hoàn tác lỗi: vẫn giữ nút Hoàn tác để thử lại.
- File không đọc được (hỏng, phiên bản mới hơn, đang mở ở cửa sổ khác): **không ghi đè**; lần mở này chạy trong bộ nhớ, toast "Không mở được dữ liệu đã lưu. Lần này chưa lưu thay đổi." ở lại tới khi có toast khác. Lý do ghi vào log.

## Danh sách thông minh (lọc hiển thị, không đổi core)
| Danh sách | Icon | Điều kiện | Phím |
|---|---|---|---|
| Tất cả | inbox | mọi việc | Ctrl 1 |
| Đang làm | circle | `!done` | Ctrl 2 |
| Quan trọng | star | `important` | Ctrl 3 |
| Đã xong | circle-check | `done` | Ctrl 4 |

Icon đơn sắc (`icon`, mục đang chọn → `text`).

Mỗi mục có số đếm. "Tất cả" và "Quan trọng" gom việc đã xong xuống nhóm **Đã xong · n** (thu gọn được, có nút "Xoá hết").

## Thành phần
1. **Tiêu đề**: tên danh sách; dòng phụ: bánh tiến độ nhỏ + `Còn 3 việc · xong 1` (xong hết: `Xong cả 4 việc`; trống: chỉ "Chưa có việc nào").
2. **Bộ lọc**: chip dưới tiêu đề (icon · tên · số, số ẩn khi 0).
3. **Ô nhập**: desktop ngay trên danh sách (nền nhạt, focus thì nổi lên); mobile nổi ở đáy. `+` · "Việc gì tiếp theo?"; có chữ → nút gửi tròn. Enter thêm và **giữ focus**.
4. **Hàng việc**: checkbox · tên · sao (luôn hiện nếu quan trọng, tô đặc) · thùng rác (chỉ khi hover/chọn). Việc xong: gạch ngang, chữ phụ.
5. **Trống**: icon trong vòng nền nhạt, tiêu đề, mô tả theo danh sách (không nút — ô nhập ngay trên). "Đang làm" trống vì đã xong hết → **ăn mừng**: chấm xong màu ngọc, "Xong hết rồi · Nghỉ tay chút đi."
6. **Toast**: viên nang nổi ở đáy: "Đã xoá “…”" + "Hoàn tác (Ctrl Z)", tự đóng 5s.
7. **Tìm** (desktop, Ctrl K hoặc ô tìm trên thanh trên): gõ → việc khớp tên trước (tối đa 6, không dấu), rồi lệnh đang dùng được (nhóm Danh sách / Thao tác / Giao diện). Chọn việc → chuyển sang danh sách chứa nó, mở nhóm "Đã xong" nếu cần, chọn việc đó.
8. **Menu ngữ cảnh**: chuột phải (desktop) / nhấn giữ (mobile): đánh dấu xong, gắn sao, sửa tên, xoá.

## Hành vi
- **Xoá có hoàn tác**, không hỏi xác nhận; hoàn tác đưa việc về đúng chỗ.
- **Việc vừa xong đứng yên ~640ms** rồi mới vào nhóm "Đã xong".
- **Sửa tên tại chỗ**: double-click, Enter hoặc F2 (desktop) / chạm tên (mobile). Enter lưu, Esc huỷ, rời ô thì giữ nếu hợp lệ.
- **Chọn**: click hoặc phím; hàng chọn có nền `selected` khi danh sách có focus và hiện hành động.
- **Hành động ẩn = không render** (không có vùng bấm vô hình).
- **Theme**: theo hệ thống; nút ☀/☾ trên thanh trên xoay vòng Theo hệ thống → Sáng → Tối; cả ba cũng có trong bảng lệnh.
- "Thêm việc mẫu" chỉ ở bản debug (bảng lệnh).

## Bàn phím (desktop)
Phím của danh sách chỉ chạy khi **chính danh sách** có focus, không khi đang gõ trong ô nhập hay ô sửa tên (chúng nằm trong danh sách; context `TodoList && !typing`). Có test tương tác: `apps/desktop/src/todo/view_tests.rs`.

| Phím | Ngữ cảnh | Hành động |
|---|---|---|
| ↑ ↓ / k j | danh sách | chọn hàng |
| Space | danh sách | tick / bỏ tick |
| Enter, F2 | danh sách | sửa tên |
| S | danh sách | gắn / bỏ sao |
| Delete, Backspace | danh sách | xoá (có hoàn tác) |
| N, Ctrl N | danh sách / mọi nơi | focus ô nhập |
| Esc, ↓ | ô nhập | về danh sách |
| Esc | đang sửa tên | huỷ |
| Ctrl K | mọi nơi | tìm việc hoặc lệnh (↑ ↓ chọn, Enter mở/chạy, Esc đóng) |
| Ctrl 1–4 | mọi nơi | chuyển danh sách |
| Ctrl Z | ngoài ô nhập | hoàn tác xoá |

## Co giãn (desktop)
Một cột rộng tối đa 680 cho mọi cỡ. Tối thiểu 640×520. < 860px: lề 40 → 20, nút tìm kiếm chỉ còn icon.

## Motion (token `motion`)
| Sự kiện | Hiệu ứng |
|---|---|
| Tick | nền checkbox → `done` (base, standard) + ✓ pop (spring); chữ → phụ |
| Gắn sao | sao pop (spring) |
| Thêm / hoàn tác | hàng fade + trượt lên 8px (slow, decelerate) |
| Xoá | mờ nửa đầu, thu chiều cao (base, **standard**) → rồi commit vào core |
| Tiến độ | bánh tròn tween (slow); không animate khi giảm chuyển động |
| Đổi danh sách | crossfade (fast) |
| Toast / bảng lệnh | fade + trượt (base / fast, decelerate) |
| Giảm chuyển động | chỉ fade 100ms (desktop `APP_REDUCE_MOTION=1`; iOS Reduce Motion; Android animator scale 0) |

## Accessibility
- Mọi cặp chữ/nền đạt WCAG AA ở **cả sáng và tối** (kiểm khi chọn màu).
- Trạng thái không chỉ dựa vào màu.
- Mobile: vùng chạm ≥ 44pt/dp; nhãn accessibility cho checkbox, sao, xoá, sửa tên.

## Ngôn ngữ
Giao diện tiếng Việt (Be Vietnam Pro đủ dấu; iOS: Be Vietnam Pro cho tiêu đề, SF Pro cho nội dung).
