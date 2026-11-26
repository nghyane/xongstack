# Thương hiệu: xong

![](../design/brand/brand-sheet.png)

## Ý tưởng

Khoảnh khắc đáng giá nhất của một app việc cần làm là lúc **tick xong**. Mọi thứ của thương hiệu xoay quanh khoảnh khắc đó: tên là nó, logo là nó, màu duy nhất chỉ xuất hiện ở nó.

- **Tên:** `xong` — viết thường trong logo; trong câu viết "Xong".
- **Khẩu hiệu:** *Việc gì cũng xong.*
- **Tính cách:** gọn · ấm · dứt khoát. Không ồn, không màu mè, không khen quá đà.

## Logo — "chấm xong"

Hình tròn có dấu ✓: chính là checkbox đã tick, phóng to. Sản phẩm là logo.

| Biến thể | Dùng khi | Màu |
|---|---|---|
| Theo theme (`BrandMark::new`) | cùng hình với checkbox đã tick (không đặt cạnh tên app) | sáng: tròn mực + ✓ chanh · tối: tròn chanh + ✓ mực (`done` / `onDone`) |
| Nhận diện (`BrandMark::new().identity()`) | icon app, ăn mừng "Xong hết rồi", tài liệu | tròn chanh + ✓ mực (`brand` / `onBrand`) |
| Wordmark trong app | thanh trên | chỉ chữ `xong` (Be Vietnam Pro SemiBold) — **không** kèm chấm xong |
| Wordmark tài liệu | README, store, slide | chấm xong + `xong` (`wordmark-*.png`) |
| Icon ứng dụng | launcher, store | squircle mực, chấm xong 52%, ✓ 60% của chấm |

Không: đổi màu chấm, thêm viền/bóng/gradient, xoay, đặt chữ khác cạnh mark, kéo giãn.

**Trong app, chấm xong chỉ xuất hiện ở nơi nó đúng nghĩa "xong"** (checkbox đã tick, ăn mừng). Đặt nó cạnh tên app làm người dùng tưởng là một việc đã tick hoặc một nút bấm — nên thanh trên chỉ có chữ.

## Màu

| Tên | Giá trị | Vai trò token | Dùng |
|---|---|---|---|
| **Chanh** | #CCF54A | `brand` | màu của "xong": icon, logo, ăn mừng — **chỉ làm nền**, nội dung trên nó là mực |
| **Mực** | #0A0A0B | `onBrand` | chữ/dấu trên chanh, nền icon app |
| Xong · sáng | #18181B + ✓ chanh | `done` / `onDone` | checkbox đã tick, bánh tiến độ (theme sáng) |
| Xong · tối | #CCF54A + ✓ #111113 | `done` / `onDone` | checkbox đã tick, bánh tiến độ (theme tối) |

Phần còn lại của giao diện đơn sắc (`docs/DESIGN.md`). Chanh trên nền trắng chỉ 1.26:1, nên **không bao giờ** dùng chanh làm chữ, đường mảnh hay viền trên nền sáng. Đó là lý do có cặp `done`, đổi chỗ theo theme mà vẫn ≥ 15:1 ở cả hai.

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

Khoảnh khắc "xong": nền checkbox chuyển sang `done`, dấu ✓ bật lên (spring), chữ mờ và gạch ngang, việc đứng yên ~640ms rồi mới vào nhóm "Đã xong". Khi danh sách "Đang làm" trống vì đã xong hết, chấm xong lớn xuất hiện (ăn mừng).

## Tài sản

`python3 -I tools/brand.py` dựng lại toàn bộ từ `design/tokens.json` và font trong repo:
`design/brand/mark.svg`, `app-icon.svg`, `app-icon-1024.png`, `wordmark-light.png`, `wordmark-dark.png`, `brand-sheet.png`. Đổi màu thương hiệu = đổi token rồi chạy lại script, không sửa ảnh tay.
