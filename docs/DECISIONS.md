# Quyết định đã chốt

Mỗi dòng: quyết định — lý do (sự cố đã gặp). Đổi một quyết định thì sửa dòng đó, kèm lý do mới.

## Quy trình thiết kế

- **Thiết kế = style + hình học; cả hai là token.** — Nguyên nhân gốc của nhiều vòng "sửa mãi vẫn lệch": chỉ màu/viền được đo và đưa vào token; vị trí thì mỗi component tự chọn padding bằng mắt (~40 giá trị `pl_4`, `pl_5`, `px_3`, `pr_1p5`…). Thang `space` có trong `tokens.json` nhưng bộ sinh chưa từng xuất ra nên không ai dùng. Kết quả đo: một card có 5 cột chữ (17/39/49/61), 3 tâm icon, sidebar 3 mép trái, hai cột bắt đầu ở hai độ cao. Sửa: token `layout` + một primitive `line()`; cấu trúc dòng nằm ở một chỗ nên không thể lệch riêng lẻ.
- **Đánh giá giao diện bằng số đo, không bằng ảnh thu nhỏ.** — Ảnh tổng nhìn "ổn" trong khi cột chữ lệch 12px; `tools/keylines.py` in ra từng keyline.

- **Có ảnh tham chiếu thì đo toàn bộ trước** (nền, mặt, viền, chữ ×3, accent + nơi dùng, bo góc, kích thước, font), ghi `design/reference-spec.md`, đánh dấu phần *suy ra*. — Ba vòng sửa theo cảm nhận ("nhìn như 3D" → thêm bóng, ánh sáng trong, glow) đều sai; style thật chỉ là mặt phẳng + viền 1pt.
- **Đo theo màu phổ biến của từng vùng, đủ RGB, trên ảnh gốc**; chữ thì lấy lõi nét. — Đo kênh đỏ vài pixel, trên ảnh thu nhỏ, đã cho kết luận "khớp" khi nhiệt độ màu và accent lệch hẳn.
- **Đổi style = viết lại tầng hiển thị theo spec**, không vá dần. — Vá từng thuộc tính làm style trộn (glow tím + chữ lạnh + accent khắp nơi).
- **Sửa ở gốc (token, component), không thêm checker cấm pattern trong màn hình.** — Checker regex chỉ bắt điều mình đã nghĩ ra và vẫn xanh khi giao diện sai; màn hình nay không chạm được màu.

## Style

- **Bề mặt = mặt phẳng + một viền 1pt gradient trên→dưới.** GPUI viền đơn màu nên vẽ bằng khung đệm 1px (`theme::frame`).
- **Không bóng, glow, ánh sáng trong, gradient fill, Liquid Glass.**
- **Accent chỉ cho thương hiệu, icon tính năng, sao, lỗi.**
- **Đường chia trong bề mặt dùng `strokeBottom`, thụt thẳng hàng chữ (48) hoặc 16 giữa các phần.** — Hairline trang (`#1F1F21`) chỉ 1.04:1 trên mặt, vô hình.
- **Ghost trên bề mặt dùng `strokeTop`** (cùng lý do).
- **Highlight trong card là chip lùi 4px, bo `CHIP`.** — GPUI chỉ cắt theo hình chữ nhật; nền hàng tràn cạnh làm vuông góc bo của card.
- **`textTertiary` không mang thông tin**; mọi chữ phụ có nghĩa dùng `textSecondary`.
- **Trạng thái không chỉ bằng màu**: sao tô đặc, checkbox có ✓, việc xong gạch ngang.
- **Font phải đủ tiếng Việt** (Inter, Playfair Display). — Instrument Serif thiếu 92 glyph, chữ "Việc" trộn hai font.
- **GPUI không có letter-spacing** → `tracked()` chèn hair space.

## Motion

- **Thay đổi layout dùng `standard`, không `accelerate`.** — Xoá với accelerate: 60% thời gian không thấy gì, rồi một khung trống.
- **Xoá: mờ trong nửa đầu, thu chiều cao suốt thời gian, commit vào core sau animation + 1 frame.** Hàng đã bị core xoá thì không còn để animate.
- **Item đổi vị trí sau thao tác đứng yên ~640ms (settle) rồi mới chuyển**, vào chỗ mới bằng enter. — Tick xong nhảy ngay xuống nhóm, người dùng không thấy phản hồi.
- **Quyết định animate từ diff, trước khi áp; `generation` làm id animation đổi để phát lại đúng một lần.** Lần render đầu không animate.
- **Luôn hỗ trợ giảm chuyển động** (desktop `APP_REDUCE_MOTION=1`, iOS Reduce Motion, Android animator scale 0).

## Tương tác

- **Thao tác phá huỷ có hoàn tác, logic ở core** (`Removal` / `restore`). Không hỏi xác nhận.
- **Ẩn hành động = không render**, giữ chỗ bằng khoảng trống. — `opacity(0)` để lại vùng bấm vô hình.
- **Focus chỉ hiện khi dùng bàn phím**; mouse-down trong danh sách tắt nó.
- **Phím một ký tự chỉ bind trong context danh sách**, không ở tổ tiên ô nhập. — Gõ "s" vào ô nhập từng bị nuốt.

## Kiểm chứng

- **Mọi trạng thái cần review là một scenario**; ảnh chụp bằng `tools/snap.py`, xác định (ngày cố định, giảm chuyển động, cửa sổ ở góc trên-trái, con trỏ nằm ngoài cửa sổ).
- **Luôn `cargo build` trước khi chụp** (`snap.py` tự làm). — Từng chụp binary cũ sau khi chỉ chạy clippy.
- **Mỗi lần chụp một Xvfb riêng, display ≥ 140.** — Display `:99` trùng Xvfb đang chạy, chụp nhầm màn hình khác.
- **Motion soi từng khung** (`tools/capture-motion.py`), không xem GIF tốc độ thật.
- **Tách lỗi app với lỗi bài test** trước khi sửa. — "Undo hỏng" thật ra là toast đã tự đóng sau 5s vì bài test chậm.
- **Ghi rõ phần chưa kiểm được** (UI iOS/Android chưa build ở đây).

## GPUI (gpui-kit 0.7)

| Vấn đề | Cách làm |
|---|---|
| `with_animation` chạy một lần theo `ElementId` | Gắn generation vào id |
| Không có layout animation | Settle + enter ở chỗ mới |
| Cắt nội dung chỉ theo hình chữ nhật | Highlight lùi vào trong bề mặt bo góc |
| `Input` tự đệm chữ 10px | `.px(px(0.))` trên `Input` (style của caller áp sau); `line()` đặt vị trí |
| `Text` của GPUI trùng tên khi glob import | Component chữ tên `Label` |
| `gen` là từ khoá (edition 2024) | `generation` |
| `use gpui_kit::*` che `#[test]` | Import tường minh trong `mod tests` |
| Xvfb không có WM: không áp min size | Kiểm breakpoint bằng scenario có `size` |
| `xdotool` không khớp tiêu đề có dấu; `type` mất dấu cách | So tên trong code; truyền cả chuỗi một đối số |
