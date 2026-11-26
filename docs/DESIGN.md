# Design system

Ba tầng, mỗi tầng một nơi:

1. **Token** — `design/tokens.json`: màu, chữ, bo góc, motion **và bố cục** (`layout`).
2. **Component** — `crates/ui/src/components/` (desktop): cách dùng token, theo ý nghĩa.
3. **Màn hình** — ghép component. Không có màu, cỡ, viền ở đây.

Xem tất cả: `cargo run -p app_desktop -- --gallery` hoặc `python3 -I tools/snap.py gallery`.

## Style trong một đoạn

Chỉ chế độ tối. Nền đen có vệt sáng trung tính mờ phía trên. **Bề mặt** (card, ô nhập, toast) = mặt phẳng `#1C1C1E` + **một viền 1pt gradient** (`#272729` trên → `#161618` dưới). **Ghost** = trong suốt + hairline. Chữ kem ấm `#F5F0E8`; chữ phụ `#898683`. **Accent** đất nung `#D75931` chỉ cho: chữ thương hiệu, icon tính năng, sao đã gắn, chữ lỗi. Nút chính nền kem chữ đen; disabled → ghost. Không bóng, glow, gradient fill.

## Bố cục (keyline)

Thiết kế gồm hai nửa: **style** (màu, viền, chữ) và **hình học** (mọi thứ nằm ở đâu). Hình học cũng là token (`tokens.json > layout`, sinh ra `layout::*` / `DS.Layout` / `AppLayout`).

Mọi dòng nội dung trong một bề mặt có cùng cấu trúc, dựng bằng **một** hàm `theme::line()`:

```
|← INSET 16 →|← LEADING 20 →|← GAP 12 →| chữ …                  | hành động |← TRAILING_INSET 8 →|
             icon / checkbox / chevron    ↑ TEXT = 48 (luôn, có hay không có icon)
```

| Keyline | Giá trị | Áp dụng |
|---|---|---|
| Tâm cột icon | 16 + 10 = 26 | ô nhập `+`, checkbox, chevron "ĐÃ XONG" |
| Cột chữ `TEXT` | 48 | chữ ô nhập, tiêu đề việc, "ĐÃ XONG", tóm tắt footer, chữ lỗi, đường chia giữa các hàng |
| Mép phải hành động | 8 | nút icon, nút quiet; trong capsule thì **đồng tâm** (khoảng cách bằng nhau mọi phía) |
| Highlight | lùi 4 | nền hover/chọn của hàng |
| Sidebar | 12 + 12 = 24 | brand, nhãn, icon mục, footer |
| Trang | đỉnh 48 (cả sidebar và nội dung), lề 40 / 24 khi hẹp, khối cách nhau 32 | |

Kiểm bằng số, không bằng mắt:
```bash
python3 -I tools/keylines.py target/snapshots/default.png --box 336 165 1016 560 [--overlay out.png]
```
Mỗi dòng in ra tâm icon / chỗ chữ bắt đầu; có hơn một keyline là lệch.

## Vai trò màu (`Tone`)

| Tone | Dùng cho |
|---|---|
| `Primary` | Tiêu đề, nội dung việc, nhãn đang chọn |
| `Secondary` | Mọi chữ phụ mang thông tin (ngày, số đếm, mô tả, việc đã xong) |
| `Tertiary` | Placeholder, gợi ý phím, trang trí — không cho thông tin |
| `Control` | Icon và viền control (checkbox, nút icon) |
| `Accent` | Thương hiệu, icon tính năng, sao, lỗi — không làm nền/nút/focus |

## Danh mục component

| Component | Trạng thái / biến thể | Ghi chú |
|---|---|---|
| `Label` | `display` `brand` `title` `body` `secondary` `caption` `overline` · `.tone()` `.strike()` | Display/brand dùng serif; overline viết hoa giãn chữ |
| `Glyph` | icon Lucide hoặc `star_filled()` · `.tone()` `.size()` `.pop()` | `pop` = spring khi vừa gắn sao |
| `Button` | `primary` · `quiet` · `.disabled()` | Primary disabled = ghost + chữ tertiary |
| `IconButton` | hover · tooltip | Click không lan xuống hàng |
| `Checkbox` | mở · xong · `.animate(gen)` | Xong = nền kem + ✓ đen, ✓ pop |
| `ComposerField` | `Idle` · `Focused` · lỗi (`.error()`) · `.trailing()` | Focus/lỗi chỉ đổi màu viền 1pt |
| `Card` | thường · `.focused()` · `.crossfade(gen)` | Viền thành `control` khi focus bàn phím |
| `ListRow` | thường · hover · `.selected()` · xong · `.divider()` · `RowAnimation::{Enter, Leave}` | Highlight là chip lùi 4px; hành động ẩn = không render |
| `SectionHeader` | mở · thu gọn · `.divider()` | "ĐÃ XONG · n" |
| `ListFooter` | tóm tắt + nút `quiet` | |
| `Divider` | `item()` (thụt 48) · `section()` (thụt 16) | Màu `strokeBottom` |
| `Progress` | giá trị · `.tween(from, gen)` · `.full_width()` | Không animate khi giảm chuyển động |
| `Toast` | có hành động · chỉ thông báo | Viên nang bề mặt, vào bằng fade + trượt |
| `EmptyState` | icon accent trong vòng ghost · `.key()` | |
| `Page` `Sidebar` `NavItem` `Brand` `PageHeader` | `.compact()` | Bố cục trang, co giãn theo breakpoint |

## Motion

Token `motion`: fast 120 · base 200 · slow 320 ms; easing standard / decelerate / spring.
Dùng qua `app_ui::motion`; quy tắc thời gian nằm trong design system, không trong màn hình:
`motion::settle()` (hàng vừa tick đứng yên trước khi chuyển nhóm), `motion::exit_commit()` (commit xoá sau animation).
`APP_REDUCE_MOTION=1`: bỏ transform, mọi animation thành fade 100ms.

## Thêm hoặc đổi component

1. Viết trong `crates/ui/src/components/`, nhận **ý nghĩa** (vai trò, trạng thái, nội dung), không nhận màu/cỡ. Khoảng cách chỉ lấy từ `layout::*`; dòng có icon/chữ/hành động thì dựng bằng `line()`.
2. Thêm mọi trạng thái vào `crates/ui/src/gallery.rs`.
3. Thêm một dòng vào bảng trên.
4. `python3 -I tools/snap.py gallery`, xem ảnh và đo `tools/keylines.py`.

Cần màu/cỡ mới → thêm vào `tokens.json` (kèm luật tương phản nếu chữ nằm trên nó), chạy `gen-tokens.py`.
