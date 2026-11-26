# Đúc kết kinh nghiệm — vòng review UI & motion (11/2026)

Bối cảnh: bản UI đầu tiên trông đẹp trên ảnh chụp nhưng review cho thấy **tương phản không đạt, gần như không có motion, không co giãn, thiếu bàn phím**. Tài liệu này ghi lại *vì sao* lỗi lọt qua và *cơ chế* để nó không lặp lại. Mỗi mục: **Triệu chứng → Nguyên nhân gốc → Quy tắc → Cơ chế chặn**.

---

## A. Design system

### A1. Tokens chép tay sẽ lệch
- **Triệu chứng:** sửa màu phải sửa 3 file (Rust/Swift/Kotlin); dễ quên một nơi.
- **Nguyên nhân:** "nguồn sự thật" chỉ là quy ước, không có công cụ.
- **Quy tắc:** nền tảng **không** tự khai báo màu/duration/radius; chỉ dùng file sinh ra.
- **Cơ chế:** `scripts/gen-tokens.py` sinh `tokens.rs`, `DesignTokens.swift`, `DesignTokens.kt`; `test-all` chạy `--check` → CI đỏ nếu file sinh ra cũ.

### A2. "Nhìn ổn" ≠ đạt tương phản
- **Triệu chứng:** chữ phụ (ngày, số đếm, placeholder) chỉ 2.4–2.7:1; viền checkbox 1.47:1; sao vàng 2.0:1.
- **Nguyên nhân:** chọn màu bằng mắt trên màn hình tốt; không ai đo.
- **Quy tắc:** chữ ≥ 4.5:1, thành phần UI (viền checkbox, icon trạng thái) ≥ 3:1 — **cả sáng và tối**.
- **Cơ chế:** cặp màu bắt buộc khai báo trong `tokens.json > contrast.rules`; `scripts/check-contrast.py` chạy trong `test-all`.
- **Bẫy phụ:**
  - Chỉ làm tối `textTertiary` thì nó trùng `textSecondary` → mất phân cấp. Phải dời **cả thang** (secondary cũng tối hơn).
  - Dấu ✓ trắng trên xanh lá ở chế độ tối chỉ 2.3:1. Thay vì làm xỉn màu thương hiệu, thêm token **`onSuccess`** (tối ở dark mode). Tương tự `accentSolid` cho nút có chữ trắng và `accentInverse` cho nút trên toast.

### A3. Trạng thái chỉ bằng màu
- Sao "đã gắn" và "chưa gắn" cùng hình, khác màu → người mù màu không phân biệt.
- **Quy tắc:** mỗi trạng thái có ≥ 2 tín hiệu (hình + màu): sao **tô đặc**, checkbox có ✓, việc xong có gạch ngang.
- Lucide không có sao tô đặc → tự thêm SVG qua `AppAssets` (desktop), `star.fill` (iOS), `Icons.Filled.Star` (Android).

---

## B. Motion

### B1. Motion phải là dữ liệu trước khi là code
- **Triệu chứng:** bản đầu desktop có 0 animation; iOS/Android mỗi nơi một kiểu.
- **Quy tắc:** spec màn hình có **bảng motion** (sự kiện → hiệu ứng → token); `tokens.json > motion` có duration, easing, spring, và hành vi *reduced*.
- **Cơ chế:** `spec/screens/todo-list.md` mục Motion; token sinh ra cho cả 3 nền tảng.

### B2. Easing sai làm animation "chết rồi giật"
- **Triệu chứng:** xoá hàng: ~60% thời gian không thấy gì, rồi hàng biến mất để lại **khoảng trắng** một khung hình.
- **Nguyên nhân:** dùng `accelerate` (bắt đầu chậm) cho thao tác *có thay đổi layout*; opacity về 0 trước khi chiều cao kịp thu.
- **Quy tắc:**
  - Thu/giãn layout → `standard`. `accelerate` chỉ cho thứ rời màn hình mà **không** đẩy layout.
  - Xoá: opacity xong trong **nửa đầu**, chiều cao thu **suốt** thời gian.
  - Commit vào core **sau** animation + 1 frame.
- **Cơ chế:** comment ngay trên `Curve::Accelerate` trong `theme.rs`; bảng motion trong spec.

### B3. Animation thoát cần UI "sở hữu" việc xoá
- Khi core xoá item, hàng đó không còn để animate. → UI animate trước (`leaving`), rồi mới gọi `store.remove`.
- **Hoàn tác là logic nghiệp vụ**, thuộc core: `remove`/`clear_completed` trả `Removal`, `restore(removal)` đưa về đúng vị trí, gọi 2 lần vô hại. Mobile nhận token `TodoRemoval` qua FFI; proxy/repository giữ nó, UI không thấy type FFI.

### B4. Phản hồi phải xảy ra ở nơi người dùng đang nhìn
- **Triệu chứng:** tick xong → hàng nhảy ngay xuống nhóm "Đã xong"; animation checkbox diễn ra ở chỗ khác.
- **Quy tắc:** thay đổi làm item **đổi vị trí** cần **settle delay** (~2× `slow`) tại chỗ, rồi mới di chuyển (với animation enter ở chỗ mới).

### B5. Quyết định animate từ diff
- Desktop xem `VectorDiff` **trước khi apply**: `PushBack/Insert` → enter, `Set` với `done` đổi → checkbox, `important` bật → sao pop. Một `generation` tăng dần làm id animation đổi → animation phát lại đúng một lần.
- Lần render đầu không animate (generation 0) — tránh cả màn hình "nhảy múa" khi mở app.

### B6. Giảm chuyển động là yêu cầu, không phải tuỳ chọn
- Desktop: `APP_REDUCE_MOTION=1` (GPUI không đọc được cài đặt OS). iOS: `accessibilityReduceMotion`. Android: `ANIMATOR_DURATION_SCALE == 0`.
- Khi giảm: bỏ transform/scale/chiều cao, chỉ fade 100ms; **không** animate thanh tiến độ.

---

## C. Tương tác & accessibility

### C1. Vùng bấm vô hình
- `opacity(0)` để ẩn nút sao/xoá → vẫn bấm được ở chỗ không thấy gì.
- **Quy tắc:** ẩn = **không render** (theo hover/selection state), giữ chỗ bằng spacer để layout không nhảy.

### C2. Focus-visible
- Viền focus hiện cả khi bấm chuột → trông như lỗi. Chỉ hiện ring/thanh chọn khi người dùng **đang dùng bàn phím**; bất kỳ mouse-down nào trong danh sách tắt nó.

### C3. Phạm vi phím tắt
- Phím 1 ký tự (`s`, `space`, `n`) chỉ bind trong context **danh sách** — không bao giờ ở tổ tiên của ô nhập, nếu không sẽ nuốt ký tự khi gõ.
- `Ctrl/Cmd+Z` bind ở cấp màn hình; trong ô nhập, binding của Input (context sâu hơn) thắng → vẫn là undo chữ.
- `Esc`/`↓` trong ô nhập về danh sách: bind với context `TodoComposer > Input`.

### C4. Ô nhập
- Lỗi validate phải **tự xoá khi gõ lại**; nút "Thêm" disabled khi rỗng; focus ring rõ ràng.

### C5. Co giãn phải được test bằng cách co giãn
- Ảnh chụp 1100px đẹp; ở 560px nội dung bị cắt. Đặt `window_min_size`, breakpoint sidebar (900px) và header (760px).
- Lưu ý: Xvfb không có window manager nên **không** áp min size — kiểm breakpoint bằng `xdotool windowsize`.

---

## D. Kiểm chứng

### D1. Xem motion theo từng khung hình
- Nhìn GIF ở tốc độ thật không thấy được "khoảng trắng 1 khung hình". `tools/capture-motion.py` ghi GIF khi chạy chuỗi thao tác xdotool; cắt ra **frame strip** để soi.
- Xvfb dùng renderer phần mềm: số khung hình *khác nhau* thấp (vài chục/giây), con số "fps" của tool là số lần chụp, không phải fps của app.

### D2. Phân biệt lỗi của app với lỗi của bài test
- "Undo không chạy" thật ra là toast đã tự đóng sau 5s vì bước dựng ảnh giữa hai thao tác mất > 5s. Trước khi sửa code, tái hiện lỗi bằng thao tác liền mạch.

### D3. `clippy` không build binary
- Đã chụp màn hình bằng binary **cũ** sau khi chỉ chạy `cargo clippy`. Luôn `cargo build` (hoặc `cargo run`) trước khi chụp kiểm chứng.

### D4. Nói rõ cái gì chưa kiểm được
- iOS/Android: chưa build trong môi trường này (không có Xcode / Android SDK). Lớp Rust→Kotlin được chạy trên JVM, FFI qua Python; UI mobile cần chạy trên máy có toolchain.

---

## F. Chiều sâu ("tactile" / Liquid Glass) — vòng nâng cấp style

> ⚠️ **Đã bị thay thế bởi mục H.** Gradient fill, viền sáng/bóng trong, bóng đổ nhiều lớp, glow và Liquid Glass ở đây là *tự chế*, không có trong style tham chiếu. Giữ lại F1 (nền có ánh sáng), F3 (font tiếng Việt), F4 không còn áp dụng.

### F1. Chiều sâu cần ánh sáng nền
- Cùng một kiểu thẻ nổi trông phẳng trên nền đen tuyền, nhưng nổi hẳn khi nền có ánh sáng mờ.
- **Quy tắc:** màn hình có depth phải có `backdrop` (glow + sheen) — desktop `theme::backdrop`, iOS `DSBackdrop`, Android `Backdrop()`.

### F2. Gradient và glow làm tụt tương phản ngay dưới chữ
- Phần sáng của gradient nút (`accentTop`) làm chữ trắng còn 4.1–4.4:1; glow nền làm chữ phụ còn 4.49:1.
- **Quy tắc:** mỗi màu mới mà chữ có thể nằm trên (`elevTop`, `accentTop`, …) phải có luật trong `contrast.rules`. Riêng glow: **đo** màu nền tối nhất trên màn hình thật rồi khai báo `backdropPeak` (có chừa biên).
- Checker chỉ biết màu khai báo; hiệu ứng pha trộn (glow, kính) phải đo trên ảnh chụp.

### F3. Font "đang hot" có thể không có tiếng Việt
- Instrument Serif (rất phổ biến 2025–26) thiếu 92 glyph tiếng Việt → chữ "Đọc", "Việc" sẽ trộn 2 font.
- **Cơ chế:** `scripts/check-fonts.py` kiểm 134 ký tự tiếng Việt cho mọi font trong repo, chạy trong `test-all`. Đã chọn Playfair Display (đủ dấu); iOS dùng serif hệ thống (New York) để giữ Dynamic Type.

### F4. Màu bóng không được trùng màu nền
- Token bóng ở chế độ tối ban đầu trỏ tới `background` (#0F0F12) → bóng vô hình trên nền cùng màu. Thêm token `shadow` (đen tuyền ở tối, xám ngả tím ở sáng — bóng có màu trông tự nhiên hơn bóng xám).

### F5. Kính cho control, không cho nội dung
- iOS 26: `.glassEffect` / `.glassProminent` cho chip, nút chính, toast (lớp nổi trên nội dung). Card danh sách là nội dung → `dsRaised` (giả lập), không phủ kính.
- Bản iOS < 26 và desktop/Android không có kính thật → giả lập bằng gradient + rim light + shadow nhiều lớp (cùng token).

### F6. Đừng cho mọi thứ nổi
- Chỉ: thẻ chứa, ô nhập, chip, nút chính, toast. Các hàng bên trong thẻ vẫn phẳng — nếu cả hàng cũng nổi, màn hình rối và mất điểm nhấn.

## G. Viền phải cùng một ngôn ngữ

> ⚠️ **Đã bị thay thế bởi mục H.** Kết luận "bỏ viền, tạo mép bằng ánh sáng" là sai: style tham chiếu *có* viền 1pt. Phần đúng còn giữ: mỗi vai trò mép chỉ một cách vẽ, đường chia thụt thẳng hàng chữ, disabled không dùng opacity, quét cả helper.

- **Triệu chứng:** sau khi thêm style nổi, màn hình trộn 2 ngôn ngữ: bề mặt nổi tạo mép bằng *ánh sáng* (viền sáng phía trên, hairline mờ, bóng), nhưng vẫn còn nét kẻ đặc của style phẳng — đường chia hàng chạy sát mép (ở chế độ tối còn đậm hơn viền card), dải "ĐÃ XONG"/footer có nền riêng và nét kẻ như bảng tính, ô nhập focus bị thay viền bằng nét accent (viền neon kiểu form web), sidebar có nét dọc đặc, chip Android chưa chọn có viền xám.
- **Nguyên nhân gốc:** nâng cấp style bằng cách *thêm* lớp mới lên trên, không *rà lại* mọi chỗ đang vẽ viền. Token chỉ có `border` (một màu) nên mọi nơi đều dùng nó.
- **Quy tắc — mỗi loại mép có đúng một cách vẽ (vai trò trong `tokens.json > elevation`):**

| Vai trò | Cách vẽ | Không được |
|---|---|---|
| Mép bề mặt nổi | `raised`: viền sáng phía trên + hairline mờ + bóng | nét đặc `border` |
| Chia giữa các mục | `divider` khắc chìm (nét tối + nét sáng), **thụt vào thẳng hàng chữ** (48px desktop, 52dp Android) | chạy sát mép, nét đặc |
| Chia giữa các phần của thẻ (nhóm, footer) | divider khắc chìm thụt 16 | dải nền riêng + nét kẻ |
| Mép giữa 2 vùng (sidebar \| nội dung) | khắc dọc (nét sáng phía trong) | nét đặc |
| Rãnh lõm (track, checkbox, nhóm chip) | `well`: bóng trong | viền xám |
| Focus / lỗi | **glow mềm bên ngoài** (token `focusGlow`); mép giữ nguyên | đổi màu viền, vòng sắc 3px |
| Disabled | `recessed`: lõm vào mặt, không glow, chữ tertiary | bản enabled giảm opacity |

- **Ngoại lệ có chủ đích:** vòng checkbox giữ nét 2px `borderStrong` vì mép của thành phần UI phải đạt 3:1 (WCAG 1.4.11) — đánh dấu `edge-ok`.
- **Cơ chế:** `scripts/check-edges.py` (trong `test-all`) quét code màn hình cả 3 nền tảng, báo lỗi khi thấy nét đặc (`border_t_1`, `border_color(p.border)`, `HorizontalDivider`, `DS.Colors.border`, viền focus đổi màu, shadow chung chung).
- **Lần sửa đầu chưa triệt để (vòng 2):** `check-edges.py` chỉ quét *màn hình*, nên hairline nằm **bên trong chính helper** `raised()`/`floating()`/`accent_raised()` (và `DSRaised`, `Modifier.raised`) vẫn lọt. Hậu quả nhìn thấy:
  - mép dưới ô nhập thành một đường xám cứng (hairline + bóng sát mép cộng dồn; pixel 248 → 231);
  - nút "Thêm" có viền đặc `accentBottom`;
  - vòng focus 3px sắc nét vẫn đọc như *một đường viền đổi màu*;
  - nút disabled = bản enabled ở 45% opacity → khối tím nhạt có viền và glow.
- **Sửa:** bỏ hẳn `outlineAlpha` khỏi token (để compiler chỉ ra mọi chỗ còn dùng); mép = bóng sát mép + bóng xa + rim trong (trên) + shade trong (dưới); focus = **glow mềm** (`focusGlow`); disabled = `recessed` (lõm, không glow, chữ tertiary, màu token `recessed` có luật tương phản).
- **Cơ chế:** `check-edges.py` quét cả file helper (`theme.rs`, `DesignSystem.swift`, `Depth.kt`) và bắt "disabled bằng opacity".
- **Bài học tổng quát:** khi đổi *ngôn ngữ thị giác*, liệt kê mọi *vai trò* (mép, chia, rãnh, focus) và quyết định cách vẽ cho từng vai trò trước khi sửa code; sau đó grep mọi chỗ vẽ vai trò đó.

## H. Đo ảnh tham chiếu trước khi thiết kế (bài học gốc của F và G)

- **Triệu chứng:** 3 vòng sửa liên tiếp vẫn sai. Người dùng nói "border phá pattern" → mình hiểu là *viền xấu* → bỏ viền, tự chế mép bằng ánh sáng (viền sáng trong, bóng trong, bóng nhiều lớp, glow, kính). Người dùng: "mép ánh sáng là hack, style này không có mép kiểu đó".
- **Nguyên nhân gốc:** thiết kế theo *cảm nhận* về ảnh tham chiếu ("nhìn như 3D" → chắc có bóng/ánh sáng) thay vì **đo** nó; và diễn giải phản hồi mơ hồ theo hướng tự suy, không đối chiếu lại với tham chiếu.
- **Số đo thật (EasyComix, ảnh 3x, giá trị kênh đỏ):**

| Thành phần | Nền | Viền | Ngoài viền |
|---|---|---|---|
| Card, ô nhập | **phẳng** 28 (trên = giữa = dưới) | **1pt gradient**: trên 39 → hai bên 31 → dưới 22 | nền trang (0–7), **không bóng** |
| Chip, nút icon (ghost) | trong suốt | 1pt **đều** ~31–40 | nền trang |

  → Cảm giác "nổi" chỉ đến từ **viền 1pt sáng ở trên, tối ở dưới** + ánh sáng ở nền trang. Không bóng, không ánh sáng trong, không glow, không gradient trên mặt.
- **Quy tắc (token `surface`):**

| Vai trò | Cách vẽ |
|---|---|
| Bề mặt nổi (card, ô nhập, chip đang chọn, toast) | nền phẳng `raisedFill` + 1 viền 1pt gradient `strokeTop → strokeBottom` |
| Control ghost (chip, nút icon, nút chính khi disabled) | trong suốt + hairline 1pt đều |
| Đường chia, mép sidebar | hairline 1pt, thụt thẳng hàng chữ |
| Focus / lỗi | viền 1pt đổi sang accent / danger (**cùng độ dày**), không glow |
| Nút chính | nền accent phẳng; disabled → ghost + chữ tertiary |
| Nền trang | ánh sáng mờ (gradient) — chỉ ở nền, không ở bề mặt |

- **Khớp số đo:** bản desktop đo ra viền trên 39 / hai bên 30 / dưới 22 / nền 28 (tham chiếu 39 / 31 / 22 / 28).
- **Cơ chế:**
  - `tools/measure-surface.py <ảnh> x y [--scale 3]` — đo nền, viền và vùng ngoài viền; chạy trên tham chiếu **trước**, trên bản render **sau**.
  - `scripts/check-edges.py` cấm bóng đổ, bóng trong, glow, gradient fill, Liquid Glass và disabled-bằng-opacity trên cả 3 nền tảng.
  - Token `elevation` (các lớp bóng) bị xoá hẳn — không còn công cụ để "chế" lại.
- **Bài học tổng quát:**
  1. Có ảnh tham chiếu thì **đo trước, thiết kế sau**. "Nhìn như 3D" không có nghĩa là có bóng.
  2. Phản hồi mơ hồ ("phá pattern") → đối chiếu với tham chiếu để xác định *pattern là gì* trước khi sửa; nếu vẫn mơ hồ thì hỏi lại.
  3. Đừng thêm cơ chế mới khi phản hồi là "sai"; kiểm tra xem cơ chế hiện có có cần thiết không.

## I. Đo *toàn bộ* tham chiếu, không chỉ thuộc tính đang bị phàn nàn

- **Triệu chứng:** sau mục H, bản desktop "khớp" 4 con số mép viền (39/30/22/28), nhưng người dùng thấy style **trộn quá nhiều**. Đo lại đầy đủ: chữ lạnh (`#EDEDF2`) thay vì kem ấm (`#F5F0E8`), nền ngả xanh + glow tím thay vì đen tuyền, accent tím phủ khắp nơi thay vì đất nung chỉ ở logo/icon, 4 sắc trạng thái, 5 loại mặt, bo góc không theo quy luật.
- **Nguyên nhân gốc:**
  1. Chỉ đo **kênh đỏ** của **vài pixel** ở mép, rồi tuyên bố "khớp" — chọn số liệu có lợi; các tín hiệu thị giác lớn nhất (nhiệt độ màu, accent, nền) chưa từng được đo.
  2. Lần đo đầu dùng **toạ độ ảnh thu nhỏ** thay vì ảnh gốc.
  3. Mỗi vòng sửa một thuộc tính, không dựng spec trọn vẹn → rác của các vòng trước cộng dồn (glow, accent tím, ô phím ↵, chế độ sáng…).
  4. Checker chỉ kiểm quy tắc **do mình đặt ra**, không kiểm **độ giống tham chiếu** → vẫn xanh khi đã lệch.
  5. Tự thêm phần tham chiếu không có mà không nói rõ là "suy ra".
- **Sửa:** viết `design/reference-spec.md` (đo được vs suy ra), một bảng màu tối duy nhất đúng số đo, vai trò màu (`tokens.json > roles`), viết lại toàn bộ phần hiển thị thay vì vá từng chỗ.
- **Cơ chế:**
  - `scripts/check-reference.py`: token phải bằng số đo (`tokens.json > reference`).
  - `scripts/check-edges.py`: cấm accent làm nền/nút/tint.
  - Kiểm chứng bằng **màu phổ biến của từng vùng** + lấy lõi nét chữ (loại viền màu khử răng cưa subpixel), không bằng vài pixel lẻ.
  - Trang so sánh trực quan (ảnh cắt tham chiếu ↔ bản dựng) để người dùng tự đối chiếu.
- **Kết quả đo bản desktop:** nền, mặt, chữ chính, chữ phụ (lõi nét), accent, viền dưới **trùng tuyệt đối**; viền trên `#272729` (tham chiếu `#262628`–`#272729`).
- **Bài học tổng quát:**
  1. Trước khi nói "khớp", liệt kê **mọi** thuộc tính thị giác (màu nền, mặt, chữ ×3, accent + chỗ dùng, viền, bo góc, kích thước, chữ) và đo từng cái.
  2. Một con số khớp không chứng minh giao diện khớp; đặt ảnh cạnh nhau ở cùng tỉ lệ.
  3. Khi đổi style, **viết lại** lớp hiển thị theo spec mới; vá từng chỗ là cách style bị trộn.
  4. Phần tự suy ra phải được ghi là suy ra.

## E. Ghi chú riêng cho GPUI (gpui-kit 0.7)

| Vấn đề | Cách làm |
|---|---|
| Không có transition cho `hover` | Chấp nhận hover tức thì; animate các thay đổi trạng thái thật bằng `with_animation` |
| Không có layout animation (FLIP) | Dùng settle delay + enter animation ở vị trí mới |
| `with_animation` chạy 1 lần theo `ElementId` | Đổi id (gắn generation) để phát lại |
| `gen` là từ khoá dành riêng (edition 2024) | Đặt tên `generation`, `bump()` |
| `use gpui_kit::*` che `#[test]` | Trong `mod tests` import tường minh, không `use super::*` |
| Escape của Input không export | Bind action riêng với context `TodoComposer > Input` |
| `xdotool search --name` không khớp tiêu đề có dấu | Lặp các cửa sổ và so tên trong code |
| `xdotool type` với nhiều đối số mất dấu cách | Truyền cả chuỗi là 1 đối số |

---

## Checklist trước khi coi một màn hình là "xong"

- [ ] `scripts/test-all.sh` xanh (contrast, tokens, fmt, clippy, test, FFI smoke, desktop test).
- [ ] Spec có bảng **Motion**, **Bàn phím**, **Co giãn**, **Accessibility** cho màn hình.
- [ ] Mọi thay đổi trạng thái có phản hồi trong ≤ 200ms; không animation nào > 320ms (trừ settle).
- [ ] Đã quay `capture-motion.py` cho: tạo, cập nhật, xoá, hoàn tác — soi frame strip, không có khung trống/giật.
- [ ] Thử ở chiều rộng tối thiểu và giữa các breakpoint.
- [ ] Đi hết luồng chính chỉ bằng bàn phím; focus luôn nhìn thấy được khi dùng phím.
- [ ] Bật giảm chuyển động: không còn transform, không vỡ layout.
- [ ] Sáng + tối đều chụp lại ảnh trong `design/screenshots/`.
- [ ] Thao tác phá huỷ có hoàn tác (logic ở core) hoặc xác nhận.
- [ ] Có ảnh tham chiếu: `design/reference-spec.md` đủ mọi thuộc tính (đo được / suy ra), `check-reference.py` xanh, ảnh đặt cạnh nhau cùng tỉ lệ, so màu theo vùng.
- [ ] Có nền sáng (backdrop): đo màu nền tối nhất dưới chữ và cập nhật `backdropPeak`.
- [ ] Font mới qua `check-fonts.py`.
- [ ] `check-edges.py` xanh: bề mặt = nền phẳng + viền 1pt; không bóng/glow; đường chia thụt thẳng hàng chữ.
- [ ] Ghi rõ phần nào **chưa** kiểm chứng được.
