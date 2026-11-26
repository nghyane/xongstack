# Desktop (GPUI) — quy tắc

- `gpui-kit` 0.7 (GPUI + gpui-component). API đổi nhanh: đọc mã nguồn trong `~/.cargo/registry/src/*/gpui-*` thay vì đoán.
- Vẽ **chỉ** bằng `app_ui` (`crates/ui`). Không `div().bg(..)`, không màu, không cỡ chữ trong app. Layout thuần (`v_flex`, `gap`, `key_context`, `on_action`, `track_focus`) thì được.
- Màn hình = thư mục `src/<screen>/`:
  - `model.rs`: state + quyết định, **không kiểu GPUI**, test cùng file. Trả dữ liệu để vẽ (`header()`, `entries()`, `footer()`) và `Effect` cho việc cần timer.
  - `view.rs`: `impl Render`; subscribe core (snapshot + stream cùng lúc), chạy timer, chuyển sự kiện vào model, ghép component.
- Trạng thái cần xem → `scenarios.rs`. CLI: `--scenario <tên>`, `--gallery`, `--list`, `--size WxH`.
- Phím: `todo::bind_keys`; context `TodoScreen` (cả màn hình), `TodoList` (danh sách focus), `TodoComposer > Input` (ô nhập).
- Breakpoint: < 900px sidebar icon, < 760px header xếp dọc; tối thiểu 640×520.
