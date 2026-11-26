---
name: ui-design
description: Tư duy thiết kế giao diện bắt đầu từ sản phẩm, theo thứ tự mục đích → nguyên tắc → vai trò → token → component → màn hình. Gồm cách dùng ảnh tham chiếu (học nguyên tắc, không chép pixel), màu và thương hiệu, bộ icon, và ngữ nghĩa của từng phần tử. Dùng khi thiết kế, restyle, rebrand, làm cho "hiện đại", "minimal", "đẹp hơn", chọn màu, font hoặc icon, đổi bố cục, hoặc khi người dùng gửi ảnh hay app tham chiếu ("tham khảo", "giống cái này", "style này", "kiểu nút này là gì"). Dùng cả khi họ chỉ hỏi về một nút hay một màu, vì một chi tiết thường kéo theo cả hệ.
---

# Thiết kế giao diện

## Đi theo thứ tự, không nhảy cóc

1. **Sản phẩm**: ai dùng, để làm gì, khoảnh khắc quan trọng nhất là gì (với app việc cần làm là lúc tick xong). Mật độ, kiểu tương tác, có cần sáng/tối hay không đều suy ra từ đây.
2. **Nguyên tắc**: 5–8 câu, viết vào file thiết kế. Ví dụ: "một màu, chỉ dùng cho khoảnh khắc chính"; "một hình, một nghĩa"; "chiều sâu bằng tông màu, bóng chỉ cho lớp nổi".
3. **Vai trò trước giá trị**: `text`, `textSecondary`, `surface`, `raised`, `accent`, `done`… định nghĩa cho mọi theme.
4. **Token**: màu, chữ, bo góc, **khoảng cách và keyline**, motion, icon (cỡ, độ dày nét). Cùng tên, cùng giá trị trên mọi nền tảng; đổi thì đổi cả ba trong một commit.
5. **Component** đặt tên theo ý nghĩa (`Button::primary`, `ListRow`), sau đó mới đến **màn hình**.

## Ảnh tham chiếu

- Xác định cần lấy **gì** từ tham chiếu: một kiểu nút, một cảm giác, hay cả hệ thống. Mặc định lấy nguyên tắc, không lấy pixel. Tham chiếu là sản phẩm khác loại thì càng chỉ nên lấy nguyên tắc.
- **Nhìn toàn cảnh trước** và ghi ra nguyên tắc: nền sáng hay tối, ấm hay lạnh, mấy màu và accent nằm ở đâu, mấy loại bề mặt, bo góc, có viền hay không. Chỉ đo một giá trị cụ thể khi thật cần (một mã màu, một độ dày).
- Mỗi chi tiết dựng ra phải có lý do từ tham chiếu hoặc từ nguyên tắc của sản phẩm; phần tự nghĩ ra thì nói rõ. Không thêm hiệu ứng mà tham chiếu không có.
  > Lỗi đã gặp: tự chế viền sáng và glow cho "nút nổi"; người dùng nhận xét "méo ánh sáng là hack".
- Đặt tham chiếu và bản dựng cạnh nhau trước khi nói "giống".

## Ngữ nghĩa: mỗi phần tử trả lời được hai câu

Hai câu đó là "nó là gì?" và "bấm vào thì sao?".
- **Một hình, một nghĩa.**
  > Lỗi đã gặp: logo hình checkbox đã tick đặt cạnh tên app làm người dùng hỏi "dấu tích có tác dụng gì?".
- Trông như việc gì thì phải làm được việc đó.
  > Lỗi đã gặp: nút "Tìm kiếm" trông như một nhãn chữ, và chỉ mở danh sách lệnh chứ không tìm được việc.
- Không đặt hai control cùng một việc cạnh nhau. Số 0 là nhiễu. Ẩn thì không render, để không còn vùng bấm vô hình.
- Trạng thái không chỉ thể hiện bằng màu: thêm ✓, tô đặc, gạch ngang.

## Màu và thương hiệu

- Ít màu thì màu mới có nghĩa: giao diện đơn sắc, màu chỉ dùng khi mang nghĩa (xong, gắn sao, lỗi).
- Màu thương hiệu nên **trầm**: độ bão hoà vừa phải, tương phản đủ (4–8:1) chứ không tối đa. Neon đặt cạnh đen là chói. Dựng vài phương án **trên chính component** rồi mới chọn.
- Khi chọn màu, kiểm tương phản WCAG một lần cho mọi cặp chữ/nền ở **mọi theme**. Sau đó nhìn ảnh: đủ số mà vẫn chói hoặc nhạt thì vẫn là chưa tốt.
- Font phải có đủ ký tự của ngôn ngữ; với tiếng Việt thì kiểm đủ dấu.

## Kiểm kê sự nhất quán trước khi nói xong

- **Icon**: một bộ, một độ dày nét, một cỡ chuẩn. Bản "đặc" là bản rỗng tô màu. Widget của thư viện cũng phải dùng bộ icon của mình.
- **Khoảnh khắc chính có chi tiết mạnh nhất**.
  > Lỗi đã gặp: dấu ✓ trong checkbox từng mảnh hơn cả vòng tròn bao quanh nó.
- Đếm số màu, số bo góc, số loại bề mặt, số kiểu viền. Mỗi thứ phải có lý do để tồn tại.
- Bố cục: mọi dòng chung keyline (icon nằm trong một cột cố định, chữ cùng mép); khoảng cách chỉ lấy từ token.

## "Hiện đại", "minimal" thường nghĩa là gì

Thường là: bớt khung và viền; đơn sắc cộng một màu có nghĩa; chiều sâu bằng tông màu; dùng chữ để phân cấp; khoảng trắng đều; chuyển động ngắn và có mục đích. Không phải là thêm gradient, glow hay hiệu ứng kính vì đang mốt. Nếu người dùng có ảnh mẫu thì xin ảnh.

## Đầu ra

Cập nhật file thiết kế (nguyên tắc, vai trò, component) và file quyết định (quyết định — lý do — sự cố) cùng lúc với code, không để sau.
