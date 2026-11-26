# Desktop (GPUI) — quy tắc

- UI framework: `gpui-kit` 0.7 (GPUI + gpui-component). API GPUI thay đổi nhanh: **đọc mã nguồn crate trong `~/.cargo/registry/src/*/gpui-*`** thay vì đoán; ghim phiên bản trong `Cargo.toml`.
- Một màn hình = một struct `impl Render` (vd. `todo_screen.rs`):
  - giữ bản sao danh sách (`Vector<T>`) + `Task` lắng nghe stream diff từ core (`cx.spawn`), gọi `cx.notify()` sau mỗi batch;
  - thao tác người dùng → gọi method của store; không sửa bản sao trực tiếp.
- Style chỉ qua `theme.rs` (spec: `design/reference-spec.md`): `Palette::get()` (một bảng màu tối), `frame()` + `raised_fill()` (mặt + viền 1pt gradient), `ghost()`, `primary()`/`primary_disabled()`, `hairline_divider()`, `TypeScale` (`t_display` … `t_overline`), `radius::*`, `size::*`, `motion::*`. Nhãn viết hoa giãn rộng: `tracked()` (GPUI không có letter-spacing).
- Motion: `el.with_animation(eid("tên", id, generation), motion::animation(Speed::Base, Curve::Standard), |el, d| ...)`. Quyết định animate từ `VectorDiff` trước khi apply (xem `apply_batch`). Dùng `motion::travel/scale` để tự tắt transform khi `APP_REDUCE_MOTION=1`.
- Icon: `gpui_kit::assets::IconName` (Lucide) + icon riêng trong `theme::AppAssets` (vd. `STAR_FILLED`).
- Phím tắt: `todo_screen::bind_keys`; context `TodoScreen` (toàn màn hình), `TodoList` (danh sách có focus), `TodoComposer > Input` (ô nhập).
- Breakpoint: < 900px sidebar icon, < 760px header xếp dọc; `window_min_size` 640×520.
- Widget của gpui-component (Input…) lấy màu từ `Theme`; đồng bộ trong `apply_component_theme`.
- Thường dùng: `use gpui_kit::{prelude::FluentBuilder as _, *};` cho `.when/.when_some`.
- Kiểm tra UI trên Linux headless:
  ```bash
  Xvfb :99 -screen 0 1280x800x24 & DISPLAY=:99 cargo run -p app_desktop &
  # chụp: python3 -c "from PIL import ImageGrab; ImageGrab.grab(xdisplay=':99').save('shot.png')"
  # thao tác: xdotool mousemove X Y click 1; xdotool type "..."
  # motion:   python3 -I tools/capture-motion.py out.gif "mousemove 448 321" "click 1" "sleep 0.8"
  ```
- Bẫy GPUI đã gặp: xem bảng mục E trong `docs/LESSONS.md`.
