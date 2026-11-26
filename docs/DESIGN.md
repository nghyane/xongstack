# Ngôn ngữ thiết kế

Ứng dụng quản lý việc: người dùng mở ra vài giây, thêm/tick/xoá việc rồi đi. Hướng: **minimal đơn sắc, một cột**, mang thương hiệu **xong** ([BRAND.md](BRAND.md)) — nội dung là trung tâm, khung gần như vô hình; màu ngọc chỉ xuất hiện ở khoảnh khắc "xong".

## Nguyên tắc

1. **Một cột.** Thanh trên, tiêu đề, bộ lọc, ô nhập, danh sách nằm trên **một** cột canh giữa (680), một mặt phẳng. Không sidebar cho 4 bộ lọc cố định: khung không được nặng hơn nội dung.
2. **Gần nhau = liên quan.** Ô nhập ngay trên danh sách nó thêm vào; bộ lọc ngay dưới tiêu đề nó đổi; "Xoá hết" trên chính nhóm nó xoá.
3. **Đơn sắc + một màu thương hiệu.** Tương tác dùng màu chữ (đen ở sáng, trắng ở tối): nút chính, con trỏ nhập. Màu ngọc (trầm, không chói) chỉ ở khoảnh khắc "xong" (checkbox đã tick, tiến độ, ăn mừng). Màu khác chỉ mang nghĩa: sao = vàng, xoá/lỗi = đỏ.
4. **Không khung, nhiều khoảng thở.** Không ô, nút hay trạng thái nào có viền màu: focus, đang sửa và lỗi cũng không. Phân tầng bằng tông màu; lớp nổi có một vòng 1px rất nhạt (không bao giờ đổi màu) + bóng mềm.
5. **Bàn phím trước trên desktop, chạm trước trên mobile** — cùng cấu trúc (tiêu đề → chip → danh sách), khác chỗ đặt ô nhập (desktop: trên danh sách; mobile: đáy màn hình, trong tầm ngón cái).
6. **Mọi trạng thái có hình:** hover, focus, đang chọn, đang sửa, lỗi, trống, đang rời đi.
7. **Sáng và tối từ cùng một bộ vai trò**, theo hệ thống, đổi được lúc chạy.
8. **Một hình, một nghĩa.** Chấm tròn có ✓ luôn nghĩa là "việc này xong"; vì vậy logo trong app chỉ là chữ. Thứ trông như ô tìm kiếm thì phải tìm được.

## Bố cục desktop

```
┌ cửa sổ (surface) ───────────────────────────────────────────────────────┐
│            ┌ cột 680, canh giữa ─────────────────────────────┐          │
│            │ xong                 (⌕ Tìm việc hoặc lệnh ⌃K) ☀ │ thanh 56 │
│            │                                                 │          │
│            │ Tất cả                                          │ tiêu đề  │
│            │ ◔ Còn 3 việc · xong 1                           │          │
│            │                                                 │          │
│            │ (▣ Tất cả 4) ○ Đang làm 3  ☆ Quan trọng 1  ✓ 1  │ chip     │
│            │                                                 │          │
│            │ ＋  Việc gì tiếp theo?                          │ ô nhập   │
│            │ ○   Viết Rust core trước                    ★   │          │
│            │ ○   Hoàn thiện giao diện desktop                │ danh sách│
│            │ ⌄   Đã xong 1                          Xoá hết  │          │
│            │ ●   ~~Đọc kiến trúc Element X~~                 │          │
│            └─────────────────────────────────────────────────┘          │
│                     ╭ toast nổi ở đáy, giữa ╮                           │
└─────────────────────────────────────────────────────────────────────────┘
```

- Thanh trên cố định, nội dung cuộn bên dưới. Toast nổi ở đáy; bảng lệnh nổi trên scrim.
- Một bố cục cho mọi cỡ ≥ 640: < 860px chỉ giảm lề (40 → 20) và nút tìm thu thành icon.
- Khi app có danh sách do người dùng tạo (nhiều mục), `AppShell::sidebar` bật bố cục hai khung (sidebar trên canvas + cột trên tấm nổi) — đã có sẵn trong design system.

### Keyline (một hàm `line()` dựng mọi dòng)

```
|← 10 →|← 20 →|← 12 →| chữ…                          | hành động |← 10 →|
        checkbox / ＋ / chevron    ↑ chữ luôn ở 42 tính từ mép cột
```
- **Vật chứa** (hàng, chip, ô nhập) bắt đầu ở mép cột (0).
- **Nội dung** bắt đầu ở 10: tiêu đề, bánh tiến độ, icon chip, checkbox, mark của app.
- **Chữ dòng** ở 42: ô nhập, hàng việc, tiêu đề nhóm, tên app, mục bảng lệnh.
- **Hành động** kết thúc ở mép cột − 10: sao/thùng rác, nút trong thanh trên.

Kiểm bằng mắt trên ảnh chụp (`tools/snap.py`): kẻ một đường dọc tưởng tượng qua mép chữ; chỗ nào không chạm là lệch. Chỉ khi không chắc (1–2px) mới phóng to đếm pixel.

## Màu (vai trò)

| Vai trò | Sáng | Tối | Dùng cho |
|---|---|---|---|
| `canvas` | #F7F7F8 | #09090B | nền dưới sidebar (bố cục hai khung) |
| `surface` | #FFFFFF | #111113 | nền trang |
| `raised` | #FFFFFF | #19191C | lớp nổi: toast, bảng lệnh, menu, ô nhập/hàng đang focus |
| `hover` | #F4F4F5 | #1B1B1E | hover, nền ô nhập khi nghỉ, nền Kbd, vòng empty state |
| `canvasHover` | #EDEDEF | #151517 | hover trên canvas |
| `selected` | #EDEDEF | #232327 | hàng / mục đang chọn |
| `border` | #E7E7EA | #232327 | vòng 1px của lớp nổi khi nghỉ |
| `text` | #18181B | #EDEDEF | chữ chính |
| `textSecondary` | #6B6B74 | #A1A1AA | phụ đề, nhãn sidebar, việc đã xong |
| `textTertiary` | #8E8E97 | #71717A | placeholder, số đếm, gợi ý phím — không mang thông tin |
| `icon` | #71717A | #8B8B94 | icon |
| `control` | #82828B | #71717A | vòng checkbox, viền bánh tiến độ (≥ 3:1) |
| `accent` | = `text` | = `text` | nút chính, nút gửi |
| `onAccent` | #FFFFFF | #111113 | chữ/icon trên `accent` |
| `done` / `onDone` | ngọc #2C7A5A / trắng | ngọc sáng #4FAE86 / #0B1A12 | checkbox đã tick, bánh tiến độ, ăn mừng |
| `brand` / `onBrand` | ngọc #2C7A5A / trắng | như sáng | icon app (`design/brand`) |
| `starFill` / `dangerFill` / `onFill` | #A35F00 / #C42B36 / trắng | như sáng | nền nút vuốt (mobile) |
| `star` | #B47200 | #F2B33D | sao "quan trọng" |
| `danger` | #D1343F | #FF6B6B | lỗi, xoá |

Bóng: `shadow` (lớp nổi: vòng 1px + bóng mềm) và `panelShadow` (vòng 1px quanh tấm nội dung trong bố cục hai khung). Cặp chữ/nền mới: kiểm tương phản WCAG một lần khi chọn màu (≥ 4.5:1 chữ thường, ≥ 3:1 chữ lớn và viền control), cho cả hai theme.

## Chữ (Be Vietnam Pro)

| Vai trò | Cỡ / dòng / độ đậm | Dùng cho |
|---|---|---|
| `display` | 28 / 34 / 600 | tiêu đề danh sách |
| `headline` | 17 / 24 / 600 | tiêu đề empty state |
| `body` | 15 / 22 / 400 | tên việc, ô nhập |
| `callout` | 14 / 20 / 400 | sidebar, phụ đề, toast, bảng lệnh |
| `calloutStrong` | 14 / 20 / 500 | mục đang chọn, nút |
| `caption` | 12 / 16 / 400 | số đếm, gợi ý phím |
| `captionStrong` | 12 / 16 / 500 | nhãn nhóm, nhãn mục |

Không viết hoa giãn chữ.

## Icon

Một bộ icon cho cả ba nền tảng, tuyển từ Lucide (ISC), cùng hình và cùng nét: desktop `crates/ui/assets/icons` (`IconName`), Android `res/drawable/ic_*.xml`, iOS `Assets.xcassets/Icons`.

- **Một cỡ, một độ dày nét:** 16 px, nét 1.5 px — bằng vòng checkbox và viền bánh tiến độ (token `icon`). Không có biến thể nhỏ (nét sẽ mảnh hơn).
- **Dấu ✓ của checkbox** là `check-bold`: 12 px, nét 1.75 px — khoảnh khắc "xong" phải là nét rõ nhất, không phải mảnh nhất.
- **Biến thể đặc** (`star-filled`) dùng đúng hình của bản rỗng, chỉ tô: bật/tắt không đổi hình.
- **Một hình, một nghĩa:** ○ = chưa xong, ✓ trong ○ = xong (chip "Đang làm"/"Đã xong", kết quả tìm, checkbox); ☆ = quan trọng; thùng rác = xoá.
- Widget ngoài (menu chuột phải) cũng nhận bộ này qua `IconNamed`.
- Thêm icon: lấy SVG Lucide, đặt `stroke-width="2.25"` (viewBox 24 → 1.5px ở 16px); desktop: file vào `crates/ui/assets/icons` + một biến thể trong `icons.rs`; Android: vector cùng path (`ic_<tên>.xml`, 16dp); iOS: imageset (SVG, template). Chụp gallery, nhìn icon mới đứng cạnh bộ cũ: cùng độ đậm chưa?

## Hình khối và chiều sâu

- Bo góc: `xs` 6 (phím), `sm` 8, `md` 10 (hàng, ô nhập, nút), `lg` 16 (bảng lệnh, tấm nội dung), `full` (chip, toast, nút gửi).
- Hai tầng trên màn hình chính: **surface** (trang) → **raised** (vòng 1px + bóng mềm) cho thứ nổi hoặc đang focus. Chỉ tầng nổi có bóng.
- Focus / đang sửa: nổi lên (`raised` + bóng lớp nổi), không đổi màu vòng. Lỗi: icon đầu dòng thành ⓘ đỏ (`circle-alert`) + câu báo đỏ; không khung đỏ. — Khung màu 1px đọc như form web cũ trong phong cách này.

## Component

| Component | Biến thể / trạng thái |
|---|---|
| `Label` | 7 vai trò chữ × tone (`Primary` `Secondary` `Tertiary` `Accent` `Danger` …) · gạch ngang · cắt chữ |
| `Icon` | bộ xong (`IconName`, một cỡ/nét) · tone · `star_filled` · `pop` |
| `Button` | `primary` (đen/trắng) · `secondary` (nền tông `selected`, không viền) · `ghost` · `danger` × `Sm`/`Md` · disabled · icon · phím · `full_width` (theo keyline) |
| `IconButton` | ghost · `filled` (tròn, nút gửi) · tooltip |
| `Kbd` | phím tắt, nền `hover`, không viền |
| `SearchField` | nút mở tìm kiếm, trông như ô tìm (viên nang nền nhạt, kính lúp, gợi ý, phím tắt) |
| `Checkbox` | mở (vòng 1.5 px `control`; hover: vòng `text` + ✓ mờ) · đã tick (`done` + ✓ đậm `onDone`) · animate · vùng bấm 28 px |
| `TextField` | `filled` (ô nhập chính: nền nhạt, focus thì nổi lên, lỗi thì icon ⓘ đỏ) · `inline` (sửa tên, bảng lệnh) × idle / focused / error |
| `ListRow` | thường · hover · đang chọn · đang sửa · đã xong · enter/leave · menu chuột phải |
| `GroupHeader` | mở · thu gọn · hành động bên phải |
| `Chip` | bộ lọc: icon · nhãn · số (ẩn khi 0) · đang chọn |
| `NavItem` | mục sidebar (bố cục hai khung): đơn sắc · hover · đang chọn · thu gọn |
| `Segmented` | chọn 1 trong n |
| `ProgressRing` | bánh tiến độ 16px (viền + phần đã xong) · tween |
| `Toast` | viên nang · icon · hành động + phím |
| `EmptyState` | icon trong vòng `hover` · tiêu đề · mô tả · nút · `celebrate` (chấm xong `done`) |
| `BrandMark` | chấm xong (`done`): chỉ ở nơi nghĩa là "xong" |
| `CommandPalette` | ô tìm · nhóm · mục (icon, nhãn, phím) · trống |
| `AppShell` | một cột (mặc định) hoặc hai khung (`sidebar`) · `toolbar` · toast · modal (scrim) · co giãn |
| `Sidebar`, `AppBrand`, `PageHeader` | sidebar (hai khung), wordmark "xong" (chỉ chữ), tiêu đề + dòng phụ (bánh tiến độ) |
| `Fade` | crossfade khi đổi danh sách |

Xem tất cả: `cargo run -p app_desktop -- --gallery [--theme light|dark]`.

## UX

| Hành vi | Desktop | Mobile |
|---|---|---|
| Thêm | ô nhập ngay trên danh sách (Ctrl N / N), Enter thêm và **giữ focus**; có chữ → nút gửi tròn | ô nhập nổi ở đáy (tầm ngón cái) |
| Tick | click checkbox, Space | chạm checkbox |
| Sửa tên | double-click, Enter, F2 → sửa tại chỗ; Enter lưu, Esc huỷ | chạm tên |
| Gắn sao | click sao, S | vuốt phải |
| Xoá | thùng rác khi hover, Delete, menu chuột phải → toast Hoàn tác 5s | vuốt trái → snackbar |
| Tìm | Ctrl K hoặc ô tìm: gõ → **việc** khớp tên (không dấu) trước, rồi lệnh; chọn việc → chuyển đúng danh sách và chọn nó | — |
| Menu ngữ cảnh | chuột phải trên hàng | nhấn giữ |
| Đổi danh sách | chip dưới tiêu đề, Ctrl 1–4 | chip dưới tiêu đề |
| Theme | nút ☀/☾ trên thanh trên (xoay vòng) hoặc bảng lệnh | theo hệ thống |
| Việc vừa xong | đứng yên ~640ms rồi vào nhóm "Đã xong" | như desktop |

Motion giữ như cũ (token `motion`): thay đổi layout dùng `standard`; xoá: mờ nửa đầu, thu chiều cao, commit sau animation; `APP_REDUCE_MOTION=1` chỉ còn fade.

## Mở rộng

- **Màu/cỡ/khoảng cách mới** → token cùng tên ở `tokens.rs`, `DesignTokens.swift`, `DesignTokens.kt`. Đổi cả phong cách = đổi giá trị token, không sửa màn hình.
- **Component mới** → `crates/ui/src/components/`, nhận ý nghĩa (biến thể, trạng thái), không nhận màu; thêm vào gallery và bảng trên.
- **Lệnh mới** (phím tắt + bảng lệnh + menu) → một mục trong `apps/desktop/src/commands.rs`.
- **Trạng thái cần review** → một mục trong `<screen>/scenarios.rs`; chụp cả hai theme bằng `tools/snap.py` rồi nhìn.
