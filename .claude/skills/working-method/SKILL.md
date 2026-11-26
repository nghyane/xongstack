---
name: working-method
description: Cách làm việc để làm đúng yêu cầu ngay từ đầu và không lặp lỗi cũ. Gồm đọc đúng yêu cầu và giữ phạm vi, hỏi khi lựa chọn đắt, viết ra trước khi làm, sửa từ gốc khi nhận phản hồi, kiểm bằng bằng chứng, báo cáo trung thực, ghi nhớ đúng chỗ. Dùng ở đầu mọi việc thay đổi code, thiết kế hay tài liệu; mỗi khi người dùng chê, sửa hoặc hỏi lại ("vẫn sai", "vẫn còn", "lệch", "sao lại", "xác nhận…?", "sửa đi", "tự đánh giá đi"); và trước khi nói một việc đã xong. Dùng cả khi tin nhắn ngắn, mơ hồ hoặc gõ sai chính tả.
---

# Cách làm việc

Rút từ một phiên dựng app qua hơn 20 vòng phản hồi. Mỗi mục kèm lỗi thật đã gặp, để hiểu vì sao có nó.

## 1. Đọc yêu cầu trước khi chạm vào code

Viết cho mình ba dòng:
- **Người dùng nói gì**: nguyên văn. Tin nhắn ngắn, gõ bằng giọng nói hay sai chính tả thì đoán theo ngữ cảnh ("cosplay" trong câu về code là "codebase") và nói ra cách hiểu.
- **Họ muốn đạt gì**: kết quả họ sẽ nhìn thấy hoặc dùng.
- **Mình đang đoán gì**: mọi thứ không có trong câu chữ.

**Phạm vi thay đổi bằng phạm vi yêu cầu.** Phần làm thêm phải được nói ra, và không được thay thứ người dùng đang hài lòng.
> Lỗi đã gặp: được hỏi "kiểu nút nổi này là gì" rồi "sửa đi", đã chép toàn bộ style của một app đọc truyện sang app việc cần làm (nền đen, chỉ theme tối, màu đất nung). Đo đúng từng pixel nhưng sai mục đích; mất sáu vòng mới quay lại được.

Câu hỏi ("là gì", "có tác dụng gì", "vì sao", "xác nhận…?") cần câu trả lời trước. Nếu câu trả lời lộ ra vấn đề thì nói ra, rồi sửa hoặc đề nghị sửa.

## 2. Khi nào hỏi, khi nào tự quyết

Hỏi khi lựa chọn **đắt hoặc khó lùi**: bỏ một khả năng (theme sáng, một nền tảng), đổi hướng thiết kế cả app, xoá dữ liệu, hành động ra bên ngoài (push, gửi, đăng). Hỏi một lần, kèm phương án gợi ý và hệ quả của từng phương án.

Còn lại thì chọn mặc định hợp lý, làm luôn, rồi nói "đã chọn X vì Y; muốn đổi thì sửa ở Z".
> Lỗi đã gặp: tự bỏ theme sáng khi người dùng chưa chọn, vài vòng sau phải thêm lại.

## 3. Nghĩ trước, viết ra trước

Việc lớn hơn một chỗ sửa thì viết spec ngắn trước code: nguyên tắc → vai trò → con số → cấu trúc. Spec để người dùng duyệt và để chính mình đối chiếu khi làm.
> Lỗi đã gặp: vá theo từng lời chê (thêm viền, bỏ viền, thêm ánh sáng, bỏ ánh sáng) → "style trộn nhiều quá".

## 4. Nhận phản hồi: sửa từ gốc

Mỗi lời chê là một **triệu chứng**. Làm theo thứ tự:
1. Nhắc lại điều người dùng thấy, chỉ đúng chỗ (ảnh, số đo).
2. Hỏi **"vì sao lỗi này *có thể* xảy ra?"** thay vì "sửa chỗ này thế nào". Câu trả lời thường là một tầng đang thiếu: token, component, primitive bố cục, hoặc logic nằm sai lớp.
3. Tìm **mọi** chỗ cùng gốc, kể cả helper và component dùng chung, không chỉ chỗ người dùng chỉ ra.
4. Sửa ở tầng sở hữu, sao cho cách làm sai **khó viết ra được** (màn hình không truy cập được màu; khoảng cách chỉ lấy từ token). Đổi cấu trúc tốt hơn thêm checker chặn pattern.
5. Kiểm lại mọi thứ mà chỗ sửa chạm tới.
6. Ghi quyết định và sự cố vào file quyết định của dự án.

**Một vùng bị chê lần thứ hai thì dừng vá.** Nói thẳng nguyên nhân gốc và đề xuất làm lại vùng đó từ spec.
> Lỗi đã gặp: checker chỉ quét màn hình nên sót viền nằm trong helper `raised()`. Lệch lề tái diễn nhiều vòng vì có khoảng 40 padding chọn bằng mắt; chỉ hết hẳn khi khoảng cách thành token và mọi hàng dựng bằng một primitive.

## 5. Kiểm bằng bằng chứng đúng tầm câu nói

- Điều gì kiểm được thì kiểm trước khi trả lời, không trả lời theo trí nhớ.
  > Lỗi đã gặp: trả lời "không có viền"; đo lại thì có.
- Bằng chứng phải phủ đúng điều mình khẳng định. Với giao diện, bằng chứng đầu tiên là **nhìn ảnh và nghĩ** như một designer, rồi mới đến số đo, và chỉ đo chỗ mắt không chắc. Đo bốn pixel kênh đỏ không chứng minh được "khớp style"; nhìn cả ảnh thì thấy ngay bảng màu sai.
- Luôn chạy bản build mới nhất. Xem ảnh ở kích thước thật, lấy toạ độ theo ảnh gốc chứ không theo ảnh thu nhỏ.
- Trước khi sửa, tách lỗi của sản phẩm khỏi lỗi của công cụ đo.
- Kiểm theo **đường thật của người dùng**: gõ phím vào app đang chạy, tắt rồi mở lại. Test logic và ảnh tĩnh có thể cùng xanh trong khi app hỏng.
  > Lỗi đã gặp: gõ "Mua sua cho me" vào ô nhập lưu thành "Muauachome" (phím tắt nuốt chữ). Mọi test model và ảnh đều xanh; chỉ lần chạy app thật mới lộ.
- **Một test chỉ có giá trị nếu nó đỏ khi lỗi còn đó.** Viết test tái hiện, bỏ bản sửa để thấy nó đỏ, rồi mới tin nó.
- Đọc log, đừng tin mã thoát của lệnh bọc ngoài (`cmd; echo exit=$?` luôn trả 0).
- Việc agent khác làm (báo cáo, file nhị phân, đổi cấu hình) cũng cần kiểm như việc của mình: chạy lại test trên bản đã merge, xem ảnh, đối chiếu checksum.

## 6. Báo cáo

- Câu đầu là câu trả lời hoặc kết quả.
- Ghi rõ đã kiểm gì và bằng cách nào; **chưa** kiểm gì và vì sao.
- Không tự chấm điểm khi chưa có chuẩn so sánh.
  > Lỗi đã gặp: tự chấm giao diện 8/10; người dùng thấy "khá cơ bản".
- Sai thì nhận ngắn gọn, nói nguyên nhân gốc và điều đã đổi để không lặp lại.

## 7. Đơn giản hoá, đừng dựng máy móc

Agent viết code tốt; điểm yếu là kiểm chứng máy móc. Khi muốn "đảm bảo" điều gì bằng một script, checker hay công cụ đo, hỏi trước: một người có kinh nghiệm làm việc này thế nào? Thường câu trả lời là nhìn, dùng thử, nghĩ, rồi sửa thẳng trong code.
- Không script cho việc sửa code làm được (đổi tên, tạo màn hình, đổi giá trị ở vài file).
- Không test cho script, không công cụ đo chung.
> Lỗi đã gặp: để "agent tự kiểm được", từng dựng 20 script, có cả script test script. Người dùng: dự án thật không có kiểu này, và cách kiểm thì máy móc, thiếu kinh nghiệm đơn giản hoá. Bỏ còn 8, không mất lỗi đáng kể nào.

## 8. Ghi nhớ đúng chỗ

- Quyết định đổi thì **sửa** dòng cũ và ghi lý do mới; không thêm một dòng mâu thuẫn. Tài liệu sai hại hơn thiếu tài liệu, vì agent sau sẽ làm theo nó.
- Bẫy của công cụ hay môi trường (API, build, chụp ảnh) ghi thành bảng "vấn đề → cách làm" trong file quyết định.
- Trước khi kết thúc, nói ra những gì chưa được lưu an toàn (chưa push, chỉ nằm trên máy tạm).

## Tự kiểm trước khi gửi

- Đã làm đúng điều được hỏi chưa? Phần làm thêm đã được nói ra chưa?
- Có lựa chọn đắt nào mình tự quyết mà lẽ ra phải hỏi không?
- Mỗi khẳng định đã có bằng chứng tương xứng chưa?
- Đã ghi phần chưa kiểm chưa?
- Lỗi vừa sửa có thể đang nằm ở chỗ khác cùng gốc không?
