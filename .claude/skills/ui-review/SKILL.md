---
name: ui-review
description: Đánh giá giao diện trung thực, có bằng chứng. Chụp mọi trạng thái ở cả hai theme từ bản build mới, xem ở kích thước thật, đo bằng số (căn lề, màu đủ RGB, tương phản), kiểm ngữ nghĩa và độ nhất quán của từng phần tử, đặt cạnh tham chiếu để so, rồi báo cáo kèm phần chưa kiểm được. Dùng khi được nhờ review, đánh giá hay chấm điểm UI hoặc motion; khi người dùng hỏi "lệch không", "có viền không", "giống chưa", "đẹp chưa"; và trước khi báo một thay đổi giao diện là xong.
---

# Đánh giá giao diện

## Chuẩn bị bằng chứng

1. Build bản mới nhất rồi mới chụp.
   > Lỗi đã gặp: hai lần chụp nhầm binary cũ.
2. Chụp **mọi trạng thái liên quan**: trống, nhiều, chữ dài, lỗi, đang gõ, đang chọn, cửa sổ hẹp hoặc tối thiểu, có lớp nổi. Mỗi trạng thái chụp ở **cả sáng và tối**.
3. Mở ảnh ở kích thước thật và phóng to vùng nghi ngờ. Lấy toạ độ theo ảnh gốc.
4. Với chuyển động thì quay GIF hoặc tách khung hình, rồi xem từng khung.
5. Ảnh của **mọi nền tảng**, không chỉ nền tảng dễ chụp. Một luật thiết kế chỉ cài ở một nền tảng sẽ sai ở các nền tảng còn lại.
   > Lỗi đã gặp: luật "số 0 là nhiễu" chỉ có trên desktop; Android và iOS hiện "Tất cả 0" cho tới khi có ảnh Android.
6. Gõ phím, bấm và mở lại app thật cho các luồng chính. Ảnh tĩnh không thấy phím bị nuốt.

## Đo trước, nhận xét sau

- **Căn lề**: đo mép chữ và icon bằng số (công cụ keyline), không đo bằng mắt.
- **Màu**: đo đủ RGB ở nhiều vị trí. Để trả lời "có viền không": một dải sáng hơn **cả hai** phía không thể là khử răng cưa.
- **Tương phản**: mọi cặp chữ/nền và viền của control, ở mọi theme.
- **So với tham chiếu**: đặt cạnh nhau. Đo các tín hiệu lớn trước (nền, nhiệt độ màu, số màu, accent nằm ở đâu, số loại bề mặt, bo góc), rồi mới đến chi tiết.

## Danh sách kiểm

**Ngữ nghĩa**
- Mỗi phần tử là gì, bấm vào thì sao? Có hình nào đang mang hai nghĩa không?
- Control có trông giống việc nó làm, và có làm được việc nó trông giống không?
- Trạng thái có biểu hiện nào ngoài màu không?

**Nhất quán**
- Có bao nhiêu màu, bao nhiêu bo góc, bao nhiêu loại bề mặt, bao nhiêu kiểu viền? Mỗi thứ có lý do không?
- Icon có cùng bộ, cùng nét, cùng cỡ không? Widget thư viện có làm lọt icon hay kiểu lạ không?
- Khoảnh khắc chính có phải là chi tiết mạnh nhất không?

**Bố cục**
- Chữ, icon và checkbox có chung keyline không? Control nằm trong capsule có đồng tâm không?
- Ở cỡ hẹp nhất còn dùng được không? Chữ dài có bị cắt đúng chỗ không?

**Tương tác và motion**
- Focus có nhìn thấy được không? Phím tắt có nuốt mất chữ khi đang gõ không? Thao tác phá huỷ có hoàn tác được không?
- Motion có mục đích và dùng đúng easing không? Có tôn trọng chế độ giảm chuyển động không?

## Báo cáo

- Câu đầu là kết luận. Sau đó liệt kê vấn đề theo mức độ nặng, mỗi vấn đề gồm: thấy gì → số đo hoặc ảnh → gốc nằm ở tầng nào → sửa ở đâu.
- Ghi rõ phần **chưa** xem được (nền tảng chưa build, trạng thái chưa chụp).
- Không chấm điểm cảm tính. Nếu cần chấm thì nói rõ đang so với chuẩn nào.
- Không nói "khớp" hay "đúng" khi mới đo một phần.
