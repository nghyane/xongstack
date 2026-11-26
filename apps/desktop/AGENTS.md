# Desktop (GPUI) — quy tắc

- UI framework: `gpui-kit` 0.7 (GPUI + gpui-component). API GPUI thay đổi nhanh: **đọc mã nguồn crate trong `~/.cargo/registry/src/*/gpui-*`** thay vì đoán; ghim phiên bản trong `Cargo.toml`.
- Một màn hình = một struct `impl Render` (vd. `todo_screen.rs`):
  - giữ bản sao danh sách (`Vector<T>`) + `Task` lắng nghe stream diff từ core (`cx.spawn`), gọi `cx.notify()` sau mỗi batch;
  - thao tác người dùng → gọi method của store; không sửa bản sao trực tiếp.
- Style chỉ qua `theme.rs`: `Palette` (màu), `TypeScale` (`t_display`, `t_title`, `t_body`, `t_callout`, `t_caption`, `t_overline`), `radius::*`.
- Icon: `gpui_kit::assets::IconName` (Lucide). Nhớ `.with_assets(gpui_kit::assets::AllAssets)`.
- Widget của gpui-component (Input…) lấy màu từ `Theme`; đồng bộ trong `apply_component_theme`.
- Thường dùng: `use gpui_kit::{prelude::FluentBuilder as _, *};` cho `.when/.when_some`.
- Kiểm tra UI trên Linux headless:
  ```bash
  Xvfb :99 -screen 0 1280x800x24 & DISPLAY=:99 cargo run -p app_desktop &
  # chụp: python3 -c "from PIL import ImageGrab; ImageGrab.grab(xdisplay=':99').save('shot.png')"
  # thao tác: xdotool mousemove X Y click 1; xdotool type "..."
  ```
