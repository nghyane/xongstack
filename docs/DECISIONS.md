# Quyết định đã chốt

Mỗi dòng: quyết định — lý do (sự cố đã gặp). Đổi một quyết định thì sửa dòng đó, kèm lý do mới.

## Quy trình thiết kế

- **Thiết kế từ sản phẩm, không chép một app khác loại.** — Nhiều vòng trước đo và chép từng pixel style của một app đọc truyện (EasyComix): nền đen, viền 1pt gradient, chữ kem, accent chỉ cho logo. Đo đúng nhưng **sai mục đích**: một app quản lý việc cần tương tác rõ (chọn, focus, tick), cần sáng/tối, cần mật độ khác. Ảnh tham chiếu chỉ để lấy cảm hứng; nguyên tắc và vai trò viết ra trước (`docs/DESIGN.md`), rồi mới chọn số.
- **Viết spec trước khi viết code** (nguyên tắc → vai trò màu → chữ → keyline → component → UX). — Vá dần theo phản hồi làm style trộn và lệch.
- **Thiết kế = style + hình học; cả hai là token.** — Từng có ~40 padding chọn bằng mắt; một card có 5 cột chữ. Nay token `layout` + một primitive `line()`.
- **Màu mới: kiểm tương phản WCAG một lần khi chọn**, cho **mọi theme** (chữ ≥ 4.5:1, viền control ≥ 3:1). — Sao vàng trên hàng đang chọn (sáng) từng chỉ 2.79:1.
- **Đánh giá giao diện bằng mắt, trên ảnh thật, rồi nghĩ.** Chụp (`tools/snap.py`), mở ảnh, nhìn như người dùng: chỗ nào tốt, chỗ nào chưa, vì sao; sửa ở gốc; nhìn lại. Đo chỉ khi mắt không chắc, và chỉ đo đúng chỗ đó. — Từng dựng công cụ đo keyline, đo bề mặt, kiểm tương phản tự động: chúng không bắt được những lỗi đáng kể nhất (toast lỗi mang icon thùng rác, chip "Tất cả 0", chip cuối lộ 3dp, phím bị nuốt); nhìn ảnh và dùng app thì bắt được. Một lần còn đo 4 pixel kênh đỏ rồi kết luận "khớp" trong khi cả bảng màu sai.
- **Sửa ở gốc (token, component), không thêm checker cấm pattern trong màn hình.** — Màn hình không chạm được màu nên không cần checker.

## Dự án

- **Không script cho việc sửa code làm được.** Đổi tên app, tạo màn hình, đổi token ở ba file: agent sửa thẳng, như một dự án thật. Script chỉ cho việc máy làm: build mobile, sinh binding, cài SDK, chụp ảnh. — Từng có 20 script (sinh token, icon, tài sản thương hiệu, tên/id, khung màn hình; đo keyline, đo bề mặt, kiểm tương phản; và hai script chỉ để test script khác). Mỗi script là thêm thứ phải hiểu, bảo trì và kiểm; codebase không còn giống dự án thật. Nay còn 8.
- **Một giá trị, ba nền tảng, cùng tên, cùng commit**: token, icon, tên/id app. — Thay cho việc sinh code: ba file nhỏ, đọc được, agent đổi cùng lúc; lệch thì nhìn ảnh ba nền tảng là thấy.
- **Mỗi màn hình sở hữu scenario của nó** (`<screen>/scenarios.rs`); `src/scenarios.rs` chỉ là sổ đăng ký.

## Lưu dữ liệu

- **Lưu trước, đổi sau.** Core lưu danh sách đã đổi rồi mới áp vào danh sách đang hiện; lưu lỗi → `TodoError::Storage`, không gì thay đổi, không phát diff. — Màn hình không bao giờ hiện thứ chưa lưu.
- **File hỏng hoặc phiên bản lạ là lỗi, không bao giờ ghi đè.** Lần mở đó chạy trong bộ nhớ và báo người dùng; file để nguyên.
- **JSON có `version`, định dạng (`Record`) tách khỏi `Todo`, ghi nguyên tử.** — Thuần Rust (không phải biên dịch C khi cross-compile mobile), đủ cho danh sách nhỏ. SQLite/đồng bộ = implement `TodoStorage`.
- **`restore` nhận `&Removal`; FFI chỉ bỏ token khi lưu thành công.** — Hoàn tác lỗi vẫn thử lại được.
- **Mỗi thay đổi là một transaction của eyeball-im**: lưu bản trong transaction rồi mới commit; người nghe nhận một lô. — Trước đó mỗi phép là một tin riêng: xoá hơn 16 việc làm tràn bộ đệm stream, người nghe nhận `Reset` (mất animation, FFI có thể thấy nửa thay đổi). Có test, đã thấy đỏ trên core cũ.
- **`next_id` lưu trong file.** — Tính `max + 1` khi mở: xoá việc mới nhất rồi mở lại thì id bị dùng lại; test cũ ghi "id không lặp" nhưng không kiểm trường hợp đó.
- **Khoá file khi mở; nhập nhiều việc (`add_many`) là một thay đổi, tất cả hoặc không.** — Hai cửa sổ từng ghi đè nhau im lặng; nhập mẫu từng lưu N lần và có thể dừng nửa chừng.
- **Toast lỗi dùng icon cảnh báo (`circle-alert`), thùng rác chỉ cho "đã xoá".** — Toast lỗi đầu tiên mượn nguyên toast xoá, kể cả icon thùng rác: một hình, hai nghĩa.
- **Ba nền tảng báo lỗi lưu như nhau**: mọi thao tác (tick, sao, xoá, dọn, hoàn tác, sửa tên) lỗi lưu → toast cảnh báo "Chưa lưu được thay đổi. Thử lại nhé."; hoàn tác lỗi thì toast vẫn giữ nút Hoàn tác; không mở được file → toast đứng yên tới khi có toast khác. Không bao giờ hiện chữ kỹ thuật cho người dùng (ghi log). — Proxy iOS và repository Android từng nuốt lỗi của dọn/hoàn tác (`try?`, `getOrDefault(0)`), tick/sao/xoá lỗi thì im lặng, và `Unknown` hiện thẳng thông báo của Rust.
- **Sửa tên mà không đổi gì thì không lưu.** — Rời ô sửa tên (rất hay xảy ra) từng ghi file mỗi lần; ổ đầy thì hiện lỗi dù người dùng không đổi gì.

## Thương hiệu

- **Tên "xong", thương hiệu xoay quanh khoảnh khắc tick xong.** — "Việc cần làm" là mô tả, không phải tên; một app minimal cần một ý tưởng nhận ra được.
- **Một màu thương hiệu (ngọc #2C7A5A), chỉ ở khoảnh khắc "xong".** — Accent phủ khắp giao diện từng bị chê "cũ"; màu hiếm thì có nghĩa.
- **Màu thương hiệu phải trầm: bão hoà vừa, độ sáng trung bình, tương phản 4–8:1 — không tối đa.** — Chanh neon #CCF54A (bão hoà 0.9) ghép mực bị chê "chói": theme sáng là những chấm đen 17.7:1 có ✓ neon, theme tối là chấm phát sáng. So 5 phương án dựng trên chính checkbox (chanh, ngọc, ngọc trầm, rêu, đơn sắc) rồi chọn ngọc trầm. Tương phản đủ là mục tiêu; tương phản tối đa là gắt.
- **Ăn mừng dùng cùng màu `done` với checkbox** (bỏ biến thể "identity"): một hình, một nghĩa, một màu. `brand` chỉ còn cho icon app.
- **Logo là checkbox đã tick — nhưng trong app chỉ xuất hiện ở nơi nghĩa là "xong".** — Đặt cạnh tên app, nó giống hệt checkbox đã tick ở theme sáng: người dùng hỏi "dấu tích có tác dụng gì?". Nguyên tắc *một hình, một nghĩa*; thanh trên chỉ còn chữ `xong`. Chấm xong dùng cho icon app và ăn mừng.
- **Nút tìm kiếm phải trông như ô tìm và phải tìm được.** — Nút ghost "Tìm kiếm" đọc như nhãn chữ, và chỉ mở danh sách lệnh: gõ tên việc không ra gì. Nay `SearchField` (viên nang, kính lúp) + bảng tìm trả về việc (không dấu) trước, lệnh sau; chọn việc thì đưa nó ra (`TodoModel::reveal`).
- **Be Vietnam Pro** thay Inter: font Việt cho thương hiệu Việt. — GitHub bị chặn khi tải; lấy TTF từ gói npm `@expo-google-fonts/be-vietnam-pro`, kiểm giấy phép OFL + 134 ký tự trước khi đưa vào repo.
- **Tài sản thương hiệu là file trong `design/brand`** (SVG nguồn + PNG xuất ra), icon launcher Android là vector cùng hình. Đổi màu thương hiệu: đổi ở SVG, launcher Android và token `brand`, xuất lại PNG, nhìn trên nền sáng và tối. — Icon Android từng chép tay màu cũ khi màu thương hiệu đổi: lỗi này lộ ra khi đặt icon ba nền tảng cạnh nhau.

## Style

- **Minimal đơn sắc.** — Bản có accent xanh, ô nhập có viền, thanh tiến độ, icon danh sách nhiều màu, công tắc theme 3 nút bị đánh giá "quá cũ so với minimal 2026". Nay: tương tác dùng màu chữ (đen/trắng); màu chỉ mang nghĩa (sao vàng, lỗi đỏ).
- **Sáng và tối từ cùng vai trò**, theo hệ thống, đổi được lúc chạy.
- **Không khung, kể cả khi focus, đang sửa hay lỗi.** Focus/đang sửa = nổi lên (`raised` + bóng lớp nổi, vòng 1px nhạt không đổi màu); lỗi = icon ⓘ đỏ ở đầu ô + câu báo. Nút phụ là nền tông, không viền; bỏ ô `boxed`. Kbd là nền mờ không viền. — Ô đang gõ, hàng đang sửa từng có khung xám `control`, lỗi có khung đỏ: người dùng nhận xét "border không hợp style này"; cùng lúc bảng lệnh (cũng là lớp nổi) chỉ có bóng mềm và trông đúng.
- **Chiều sâu bằng tông màu**: canvas → surface → raised. **Bóng chỉ cho lớp nổi** (ô nhập nổi, toast, bảng lệnh, menu, hàng đang sửa).
- **Ô nhập nền nhạt, focus thì nổi lên** (desktop, ngay trên danh sách — xem Bố cục); mobile là viên nang nổi ở đáy (tầm ngón cái). Cùng keyline với danh sách.
- **Tiến độ là bánh tròn nhỏ, không phải cung tròn.** — Cung 25% trông như biểu tượng đang tải.
- **Danh sách không bọc card, không kẻ dòng**; hover/chọn là nền bo của cả dòng.
- **Một font (Be Vietnam Pro), không viết hoa giãn chữ.** — GPUI không có letter-spacing; chèn ký tự để giả lập là mẹo.
- **Trạng thái không chỉ bằng màu**: sao tô đặc, checkbox có ✓, việc xong gạch ngang.
- **Font phải đủ tiếng Việt.** — Be Vietnam Pro đã kiểm đủ 134 ký tự có dấu khi chọn; font khác thì kiểm lại một lần, và nhìn ảnh có chữ dài nhiều dấu.

## Icon và checkbox

- **Một bộ icon cho ba nền tảng, một độ dày nét.** — Phóng to: icon 16 px nét 1.33, icon chip 14 px nét 1.17, vòng checkbox 1.5; desktop Lucide, iOS SF Symbols, Android Material + icon tự vẽ. Nay một bộ Lucide nét 2.25/24 (= 1.5px ở 16px) cho cả ba nền tảng; bỏ cỡ nhỏ.
- **Dấu ✓ của checkbox là nét đậm nhất.** — Trước chỉ ~1 px, mảnh hơn cả vòng: khoảnh khắc thương hiệu lại là chi tiết yếu nhất. Nay `check-bold` 1.75 px.
- **Bản đặc = bản rỗng tô màu.** — Sao đặc tự vẽ khác hình sao Lucide: bấm gắn sao làm icon đổi hình và cỡ.
- **Checkbox báo trước kết quả**: hover hiện ✓ mờ; vùng bấm 28 px rộng hơn hình 20 px.
- **Widget thư viện phải nhận bộ icon của mình** (`IconNamed`). — Menu chuột phải từng vẽ icon gpui-kit: kiểu icon thứ ba lọt vào.

## Bố cục

- **Một cột, không sidebar cho 4 bộ lọc cố định.** — Đo: sidebar chiếm 21% bề ngang cho 4 mục, phần lớn để trống. Bộ lọc thành chip dưới tiêu đề (cùng cấu trúc với iOS/Android). Sidebar giữ trong design system cho khi có danh sách do người dùng tạo.
- **Ô nhập ngay trên danh sách (desktop).** — Đo: ô nhập dock ở đáy cách việc cuối 342px; thao tác chính bị tách khỏi nội dung nó tác động. Mobile vẫn để ô nhập ở đáy (tầm ngón cái).
- **Không control trùng việc đứng cạnh nhau.** — Nút "Thêm việc" trong empty state bị bỏ khi ô nhập đã nằm ngay trên.
- **Số 0 là nhiễu**: chip chỉ hiện số khi > 0 — luật nằm **trong component** của cả ba nền tảng (`Chip`, `ListChip`, `DSChip`). — Android và iOS từng hiện "Tất cả 0 · Đang làm 0" vì chỉ desktop có luật; lộ ra khi có ảnh Robolectric.
- **Chip: icon nằm trên keyline của tiêu đề**, nền chip lấn ra ngoài (`ListChipInset` Android, `screenPad - gap` iOS). — Android từng lệch 8dp.
- **Hàng chip trên Android xuống dòng (`FlowRow`), không cuộn ngang.** — Chip cuối chỉ lộ một mẩu 3dp ở mép, trông như lỗi cắt; desktop cũng xuống dòng. iOS vẫn cuộn ngang: kiểm khi build được.
- **Hành động chữ cuối dòng kết thúc thẳng với icon cuối dòng** (`GroupHeader` Android bù phần chênh giữa padding của TextButton và lề icon trong vùng chạm 48dp). — "Xoá hết" từng lệch 3dp so với sao/⋯.
- **Thanh trên thẳng cột nội dung**, không thẳng mép cửa sổ: cả trang đọc như một cột.

## Hình học

- **Mọi dòng dựng bằng `line()`**: `[10][cột icon 20][12] chữ… [10]` → chữ luôn ở 42 từ mép cột; icon/checkbox/chevron/`+` chung tâm. Tiêu đề trang thẳng mép checkbox.
- **Vòng nhạt của lớp nổi vẽ bằng bóng (1px)**, không phải border → không đẩy chữ lệch keyline.
- **Control trong capsule/ô nhập đặt đồng tâm** (cách đều mọi phía).
- **Widget ngoài (gpui-component `Input`) tự đệm chữ → triệt tiêu ở component** (`.px(0)`), keyline do `line()` quyết định.

## Motion

- **Thay đổi layout dùng `standard`, không `accelerate`.** — Xoá với accelerate: 60% thời gian không thấy gì, rồi một khung trống.
- **Xoá: mờ trong nửa đầu, thu chiều cao suốt thời gian, commit vào core sau animation + 1 frame.**
- **Item đổi vị trí sau thao tác đứng yên ~640ms (settle) rồi mới chuyển.** — Tick xong nhảy ngay xuống nhóm, người dùng không thấy phản hồi.
- **Quyết định animate từ diff, trước khi áp; `generation` làm id animation đổi để phát lại đúng một lần.** Lần render đầu không animate.
- **Luôn hỗ trợ giảm chuyển động** (desktop `APP_REDUCE_MOTION=1`, iOS Reduce Motion, Android animator scale 0).

## Tương tác

- **Mọi thao tác đi qua một chỗ xử lý lỗi** (`run(Command)` cho phím, bảng lệnh, menu, nút; `toggle_row` cho click checkbox/sao). — Click chuột từng gọi thẳng store với `let _ =`: lưu lỗi thì không báo gì, trong khi phím Space có báo.
- **Lựa chọn luôn ở hàng đang thấy** (lọc, gập nhóm, settle đều kéo nó sang hàng kế bên); hàng đang rời đi không nhận click hay phím; xoá theo đúng id đã chọn lúc bắt đầu (`remove_many`). — Từng có thể Space ở "Đang làm" rồi Delete xoá một việc đã khuất; gập "Đã xong" rồi Enter sửa tên một hàng không vẽ.
- **Timer settle có generation.** — Tick rồi bỏ tick nhanh làm hàng nhảy sai chỗ: timer cũ vẫn chạy.
- **Gợi ý phím theo nền tảng** (`mod_key!`: ⌘ trên macOS, Ctrl nơi khác), khớp `secondary-` của GPUI.
- **Thao tác phá huỷ có hoàn tác, logic ở core.** Không hỏi xác nhận.
- **Sửa tên tại chỗ** (double-click / Enter / F2); Enter lưu, Esc huỷ, rời ô thì giữ bản hợp lệ, bỏ bản không hợp lệ. Validate tên dùng chung với "thêm" ở core. iOS: Return trên tên sai cũng làm mất focus; chỉ lần mất focus đó được bỏ qua. — Từng bỏ qua mọi lần rời ô khi đang có lỗi: chạm ra ngoài thì ô sửa treo mãi.
- **Android: trạng thái vuốt không lưu qua xoay màn hình** (`remember(todo.id) { SwipeToDismissBoxState(...) }`), và về `Settled` ngay sau khi gửi lệnh xoá. — `rememberSwipeToDismissBoxState` khôi phục trạng thái `EndToStart` theo vị trí hàng: xoá xong, hàng mới vào chỗ đó hiện sẵn nền đỏ; hoàn tác thì hàng cũ hiện ra đang vuốt dở. Có test Robolectric, đã thấy đỏ trên code cũ.
- **Ẩn hành động = không render.** — `opacity(0)` để lại vùng bấm vô hình.
- **Hàng chọn chỉ hiện khi danh sách có focus**; click cũng chọn.
- **Phím của danh sách: context `TodoList && !typing`**; danh sách thêm `typing` khi ô chữ của nó (ô nhập, ô sửa tên) có focus. — Gõ "s" vào ô nhập từng bị nuốt; lần sửa đầu chỉ dùng context "TodoList", nhưng context khớp **mọi tổ tiên**: khi ô nhập chuyển vào khung danh sách, lỗi quay lại ("Mua sua cho me" lưu thành "Muauachome"; gõ "n" khi sửa tên còn tạo việc mới). Model test và ảnh đều xanh; chỉ gõ phím vào app thật mới lộ. Nay có test tương tác.
- **Bảng lệnh tìm không dấu** ("xoa" ra "Xoá").

## Kiểm chứng

- **Mọi trạng thái cần review là một scenario**, chụp ở **cả hai theme** (`tools/snap.py`), xác định: cửa sổ ở góc, con trỏ ngoài cửa sổ, giảm chuyển động. Android: `TodoListScreenshotTest` (Robolectric trên JVM, không emulator) ghi thẳng vào `target/snapshots-android/`, cùng tên khi cùng trạng thái.
- **Luôn build binary trước khi chụp** (`snap.py` tự làm; `--no-build` chỉ khi chắc chắn). — Hai lần chụp nhầm binary cũ (sau `clippy`, sau `cargo test`).
- **Mỗi lần chụp một Xvfb riêng, display ≥ 140.** — `:99` trùng Xvfb đang chạy.
- **Cắt ảnh theo vị trí thật của cửa sổ** (`xdotool getwindowgeometry`). — Không có window manager, cửa sổ nằm ở x=2: ảnh từng có 2px đen bên trái và mất 2px bên phải.
- **Tách lỗi app với lỗi bài test** trước khi sửa.
- **Ghi rõ phần chưa kiểm được** (UI iOS chưa build ở đây; app Android chưa chạy trên emulator/máy thật, chưa có `.so` Rust).
- **Kiểm tương tác qua đường thật của người dùng**: test GPUI headless gõ phím qua key map thật (`view_tests.rs`), và chạy app thật với `--data` (gõ, tắt, mở lại). — Lỗi nuốt phím ở trên lọt qua mọi test model và ảnh.
- **Test phải đỏ khi bỏ bản sửa.** — Đã thử: bỏ `!typing` thì hai test đỏ và tái hiện đúng lỗi; một test không đỏ khi có lỗi không chứng minh gì.
- **Android SDK cài ngoài repo bằng `scripts/setup-android-sdk.sh`, cmdline-tools ghim 19.0 + SHA-1.** — Ở 23.0 (mới nhất), `sdkmanager` chỉ là vỏ của CLI `android` (native), mặc định gửi số liệu sử dụng.
- **Setup cài đủ gói AGP cần: `platforms;android-36`, `build-tools;35.0.0`, `platform-tools`.** — Thiếu `platform-tools`, lần build đầu AGP tự tải nó giữa chừng.
- **Toolchain Gradle là JDK 21, bytecode vẫn 17 (`compileOptions` + `jvmTarget` Kotlin).** — `jvmToolchain(17)` trên máy chỉ có JDK 21: "Cannot find a Java installation … languageVersion=17"; chỉ đổi toolchain thì vỡ "Inconsistent JVM-target" (Kotlin 21, javac 17). Robolectric cũng cần JDK 21: `android-all` của SDK 36 là class file 65 (Java 21).
- **Gradle Android lấy Maven Central qua mirror của Google trước, Central làm dự phòng** (`apps/android/settings.gradle.kts`; Robolectric tải `android-all` lúc chạy test qua `robolectric.dependency.repo.url`). — Sau IP dùng chung, Central trả 429: "per-IP download limit for this file" cho jar lớn của Robolectric (`nativeruntime-dist-compat`), và "Your ip has exceeded rate limits" khi tải với cache Gradle trống (`kotlin-compiler-embeddable-2.2.21.pom`).
- **Unit test Android dùng đúng phiên bản thư viện app ship** (`shouldResolveConsistentlyWith` trong `app/build.gradle.kts`). — Molecule kéo `androidx.core` 1.17 vào classpath test, app có 1.15: mọi ảnh vỡ `NoSuchFieldError: R$id.tag_compat_insets_dispatch`.
- **Gradle wrapper đã đối chiếu checksum chính thức** (jar + bản phân phối 8.14.3). — File nhị phân do agent thêm vào repo phải được kiểm trước khi merge.
- **Ảnh Android là xhdpi: 1dp = 2px** (chữ ở keyline 56dp = x 112).

## GPUI (gpui-kit 0.7)

| Vấn đề | Cách làm |
|---|---|
| `with_animation` chạy một lần theo `ElementId` | Gắn generation vào id |
| Không có layout animation | Settle + enter ở chỗ mới |
| Cắt nội dung chỉ theo hình chữ nhật | Không đặt nền sát góc bo; nội dung có lề trong tấm |
| `Text` của GPUI trùng tên khi glob import | Component chữ tên `Label` (đã lặp lỗi này 2 lần) |
| `on_action` cần kiểu action cụ thể | Helper `TodoScreen::on::<A>(Command)` |
| Menu hiện binding đăng ký **sau cùng** | Đăng ký phím phụ trước, phím chính sau |
| `xdotool` không di chuột trên Xvfb trống | Màn Xvfb gấp đôi cửa sổ: con trỏ (giữa màn) nằm ngoài cửa sổ |
| `gen` là từ khoá (edition 2024); `use gpui_kit::*` che `#[test]` | `generation`; import tường minh trong test |
| `IconName` sinh lúc build | Tra `target/debug/build/gpui-kit-assets-*/out/icon_name.rs` |
| Context phím khớp mọi tổ tiên (ô nhập trong "TodoList" vẫn khớp "TodoList") | Thêm cờ vào context theo focus (`typing`) và bind `TodoList && !typing` |
| Feature `test-support` của gpui-kit không resolve (kéo GPUI thứ hai, `cocoa` pin xung đột) | dev-dep `gpui = { package = "gpui-pre", version = "=0.3.9", features = ["test-support"] }` + helper phím trong `view_tests.rs` |
| `xdotool type` trên Xvfb không có WM không vào cửa sổ | Click vào ô trước (như `capture-motion.py`) |

## FFI (uniffi)

| Vấn đề | Cách làm |
|---|---|
| Biến thể lỗi có field `message` → Kotlin lỗi biên dịch (trùng `Throwable.message`) | Đặt tên khác (`reason`); Kotlin smoke bắt được lỗi này |
| iOS: app mặc định `@MainActor`, nên binding biên dịch chung target cũng thành `@MainActor`, trong khi Rust gọi callback từ luồng của nó | Binding là target riêng `AppCoreFFI` (framework, `SWIFT_DEFAULT_ACTOR_ISOLATION: nonisolated`); app `import AppCoreFFI` (Element X: package MatrixRustSDK) |
| Kotlin: `catch (e: Exception)` nuốt `CancellationException` | Bắt lại và ném tiếp trước nhánh chung |
| Kotlin: `destroy()` chỉ giải phóng object Rust khi không còn lời gọi nào đang chạy; `subscribe` gọi trong coroutine IO có thể còn chạy lúc `close()`, nên khoá file nhả muộn và mở lại ngay báo "open in another window" (smoke đỏ 6/8 lần) | `subscribe` trên luồng tạo repository; smoke mở lại với `onError` ném lỗi (trước đó lỗi mở bị nuốt, chỉ thấy timeout) |
