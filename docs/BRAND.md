# Thương hiệu: xong

![](../design/brand/brand-sheet.png)

## Ý tưởng

Khoảnh khắc đáng giá nhất của một app việc cần làm là lúc **tick xong**. Mọi thứ của thương hiệu xoay quanh khoảnh khắc đó: tên là nó, logo là nó, màu duy nhất (**ngọc**) chỉ xuất hiện ở nó.

- **Tên:** `xong` — viết thường trong logo; trong câu viết "Xong".
- **Khẩu hiệu:** *Việc gì cũng xong.*
- **Tính cách:** gọn · ấm · dứt khoát. Không ồn, không màu mè, không khen quá đà.

## Logo — "chấm xong"

Hình tròn có dấu ✓: chính là checkbox đã tick, phóng to. Sản phẩm là logo.

| Biến thể | Dùng khi | Màu |
|---|---|---|
| Chấm xong (`BrandMark`) | ăn mừng "Xong hết rồi" — cùng hình, cùng màu với checkbox đã tick | `done` / `onDone`: sáng = ngọc + ✓ trắng · tối = ngọc sáng + ✓ đậm |
| Wordmark trong app | thanh trên | chỉ chữ `xong` (Be Vietnam Pro SemiBold) — **không** kèm chấm xong |
| Wordmark tài liệu | README, store, slide | chấm xong + `xong` (`wordmark-*.png`) |
| Icon ứng dụng | launcher, store | squircle ngọc, chấm xong trắng 52%, ✓ ngọc 60% của chấm |

Không: đổi màu chấm, thêm viền/bóng/gradient, xoay, đặt chữ khác cạnh mark, kéo giãn.

**Trong app, chấm xong chỉ xuất hiện ở nơi nó đúng nghĩa "xong"** (checkbox đã tick, ăn mừng). Đặt nó cạnh tên app làm người dùng tưởng là một việc đã tick hoặc một nút bấm — nên thanh trên chỉ có chữ.

## Màu

| Tên | Giá trị | Vai trò token | Dùng |
|---|---|---|---|
| **Ngọc** | #2C7A5A | `brand`, `done` (sáng) | icon app; checkbox đã tick, bánh tiến độ, ăn mừng (theme sáng, ✓ trắng) |
| Ngọc sáng | #4FAE86 | `done` (tối) | như trên ở theme tối (✓ #0B1A12) |
| Mực | #18181B | `accent` | nút chính, focus — phần đơn sắc của giao diện |

Phần còn lại của giao diện đơn sắc (`docs/DESIGN.md`). Ngọc là màu **trầm**: độ bão hoà ~0.45, độ sáng trung bình, tương phản 5.2:1 trên trắng; theme tối dùng ngọc sáng #4FAE86, 6.9:1 trên nền tối (ngọc gốc chỉ 3.6:1 ở đó) — đủ rõ, không chói. Nó là màu của "xong" (xanh = hoàn thành), quý và êm như ngọc.

*Lịch sử:* bản đầu dùng **chanh** #CCF54A (neon, bão hoà 0.9) ghép mực: bị đánh giá là chói — cặp neon/đen là ngôn ngữ của nước tăng lực, không phải của "nhẹ đầu". Các phương án đã so: [done-colour-options.png](../design/brand/done-colour-options.png).

## Chữ

**Be Vietnam Pro** (SIL OFL), do người Việt thiết kế cho tiếng Việt: dấu rõ, đều, không chồng chéo. Desktop và Android dùng cho toàn bộ giao diện. iOS dùng cho tiêu đề và wordmark, còn nội dung giữ SF Pro + Dynamic Type. Độ đậm: 400 nội dung, 500 nhấn, 600 tiêu đề và wordmark.

## Giọng văn

Ngắn, ấm, dứt khoát. Nói như một người bạn gọn gàng, không như hệ thống.

| Chỗ | Viết | Không viết |
|---|---|---|
| Ô nhập | Việc gì tiếp theo? | Nhập nội dung công việc tại đây |
| Phụ đề | Còn 3 việc · xong 1 | 3 công việc chưa hoàn thành, 1 công việc đã hoàn thành |
| Xong hết | Xong hết rồi. Nghỉ tay chút đi. | Chúc mừng! Bạn đã hoàn thành 100% công việc!!! |
| Chưa có gì | Bắt đầu từ một việc nhỏ. | Danh sách trống |
| Chưa xong gì | Tick một việc — nhẹ cả người. | Không có dữ liệu |
| Lỗi | Hãy nhập nội dung công việc. | Lỗi: EmptyTitle |

Quy tắc: câu ngắn; động từ trước; không chấm than; không emoji; số bằng chữ số; "xong" là từ khoá của thương hiệu, dùng khi tự nhiên.

## Chuyển động đặc trưng

Khoảnh khắc "xong": nền checkbox chuyển sang ngọc (`done`), dấu ✓ bật lên (spring), chữ mờ và gạch ngang, việc đứng yên ~640ms rồi mới vào nhóm "Đã xong". Khi danh sách "Đang làm" trống vì đã xong hết, chấm xong ngọc lớn xuất hiện (ăn mừng).

## Tài sản

`design/brand/`: `mark.svg`, `app-icon.svg` (nguồn vector), `app-icon-1024.png`, `app-icon-ios-1024.png` (→ iOS AppIcon, nền đặc), `wordmark-light.png`, `wordmark-dark.png`, `brand-sheet.png`. Android: `ic_launcher_foreground.xml` (vector) + `values/ic_launcher.xml` (màu nền).
Đổi màu thương hiệu: sửa `app-icon.svg`, `mark.svg`, màu nền launcher Android và token `brand` ở ba nền tảng; xuất lại PNG từ SVG (công cụ thiết kế, hoặc `rsvg-convert`/Pillow), rồi **mở ảnh ra nhìn** trên nền sáng và tối.
