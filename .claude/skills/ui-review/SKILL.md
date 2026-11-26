---
name: ui-review
description: Đánh giá và cải thiện giao diện như một designer có kinh nghiệm. Chụp, mở ảnh, nhìn như người dùng, gọi tên chỗ tốt và chưa tốt, nghĩ vì sao, sửa ở gốc, rồi nhìn lại; dùng thử app thật cho các luồng chính. Chỉ đo khi mắt không chắc. Dùng khi được nhờ review, đánh giá hay chấm UI hoặc motion; khi người dùng hỏi "lệch không", "có viền không", "giống chưa", "đẹp chưa", "sao trông kỳ"; khi vừa sửa giao diện; và trước khi báo một thay đổi giao diện là xong, trên bất kỳ nền tảng nào.
---

# Đánh giá giao diện: nhìn, nghĩ, sửa, nhìn lại

Kiểm giao diện không phải chạy một dây chuyền đo. Người có kinh nghiệm nhìn một ảnh là biết chỗ nào ổn, chỗ nào chưa, rồi nghĩ vì sao. Làm như vậy.

> Lỗi đã gặp: dựng công cụ đo keyline, đo bề mặt, kiểm tương phản tự động. Chúng không bắt được những lỗi đáng kể nhất: toast lỗi mang icon thùng rác, chip "Tất cả 0", chip cuối chỉ lộ 3dp ở mép, phím bị nuốt khi gõ. Nhìn ảnh và dùng app thì bắt được ngay.

## 1. Có ảnh thật

- Build bản mới rồi mới chụp (từng chụp nhầm binary cũ). Chụp ở cả **sáng và tối**, ở **mọi nền tảng** chụp được.
- Chụp đúng các trạng thái liên quan đến thay đổi: có dữ liệu, trống, chữ dài, lỗi, đang gõ, cửa sổ hẹp.
- Mở ảnh ở kích thước thật. Motion thì xem từng khung.

## 2. Nhìn như người dùng lần đầu

Trước khi nghĩ đến code, trả lời:
- **Ba giây đầu** mắt đi đâu? Đó có phải điều quan trọng nhất của màn hình không?
- Cái gì **chói**, **lệch**, **thừa**, **khó hiểu**? Cái gì trông như lỗi dù có chủ ý?
- Mỗi phần tử: nó là gì, bấm vào thì sao? Có hình nào mang hai nghĩa không?
- Cái gì **đã tốt**, cần giữ nguyên?

## 3. Gọi tên cụ thể

Mỗi điểm chưa tốt ghi một dòng: **ở đâu, thấy gì, vì sao chưa tốt**, so với nguyên tắc thiết kế của dự án, với nền tảng kia, với ảnh trước.
- Tốt: "icon chip đầu lệch khỏi mép tiêu đề khoảng 8dp; các nền tảng khác thẳng hàng".
- Không tốt: "layout chưa ổn".

## 4. Nghĩ gốc, sửa ở gốc

Hỏi vì sao lỗi này có thể xảy ra, thay vì hỏi sửa pixel này thế nào. Thường thì component thiếu một luật mà nền tảng khác có, hoặc một khoảng cách không lấy từ token. Sửa ở component hoặc token, rồi xem những chỗ khác cùng gốc.

## 5. Nhìn lại

Chụp lại. Nhìn đúng chỗ vừa sửa, **rồi nhìn cả màn hình**: sửa chỗ này có làm hỏng chỗ khác không? Đổi cấu trúc mà giao diện phải giữ nguyên thì so ảnh trước và sau theo từng pixel.

## 6. Dùng thử luồng chính

Ảnh tĩnh không thấy phím bị nuốt hay dữ liệu mất khi mở lại. Chạy app thật: gõ một câu có dấu cách và chữ "s", "n"; tick; xoá; hoàn tác; tắt rồi mở lại.

## Khi nào mới đo

Chỉ khi mắt không chắc: lệch 1–2px, hai màu gần nhau, tương phản sát ngưỡng. Đo **đúng chỗ đang nghi**, một lần, trên ảnh gốc, đủ RGB. Đừng dựng công cụ đo chung.
> Lỗi đã gặp: đo 4 pixel kênh đỏ rồi kết luận "khớp" trong khi nhiệt độ màu, accent và số màu đều sai. Mắt thấy ngay.

## Báo cáo

- Câu đầu là kết luận. Sau đó các điểm theo mức nặng, mỗi điểm gồm: thấy gì → ở đâu → gốc → đã sửa hay đề xuất.
- Nói cả cái đã tốt.
- Ghi rõ phần **chưa** xem được (nền tảng chưa build, trạng thái chưa chụp).
- Không chấm điểm cảm tính.
