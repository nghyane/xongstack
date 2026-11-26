# Desktop (GPUI) — quy tắc

- `gpui-kit` 0.7 (GPUI + gpui-component). API đổi nhanh: đọc mã nguồn trong `~/.cargo/registry/src/*/gpui-*` thay vì đoán. Tên icon: `target/debug/build/gpui-kit-assets-*/out/icon_name.rs`.
- Vẽ **chỉ** bằng `app_ui` (`crates/ui`). Không màu, không cỡ chữ, không số khoảng cách trong app; layout thuần (`v_flex`, `key_context`, `on_action`, `track_focus`) thì được.
- Màn hình = thư mục `src/<screen>/` (tạo bằng `python3 -I scripts/new-screen.py <tên> "<Tiêu đề>"`):
  - `model.rs`: state + quyết định, **không kiểu GPUI**, test cùng file. Trả dữ liệu để vẽ và `Effect` cho việc cần timer.
  - `view.rs`: `impl Render`; subscribe core (snapshot + stream cùng lúc), focus, timer, ghép component. Mọi thao tác đi qua `run(Command)`.
  - `scenarios.rs`: trạng thái đặt tên để chụp; `impl crate::scenarios::Scenario`.
  - `view_tests.rs` (khi màn hình có phím/focus): test GPUI headless, gõ phím qua key map thật.
- `app.rs`: gốc cửa sổ, giữ các màn hình, `Route` (`--screen <tên>`). `project.rs` sinh từ `project.json`.
- `commands.rs`: bảng lệnh (nhãn, icon, nhóm, phím hiển thị, `enabled`). Phím thật bind trong `todo::view::bind_keys`; context `TodoScreen`, `TodoList && !typing`, `TodoComposer > Input`, `RowEditor > Input`, `Palette > Input`. Phím của danh sách dùng `LIST` (`TodoList && !typing`): context khớp **mọi tổ tiên**, nên ô nhập nằm trong danh sách vẫn khớp "TodoList"; danh sách thêm `typing` khi ô chữ của nó có focus.
- Theme: `app_ui::init(mode)`, `attach_window` (theo OS), `set_theme_mode`. CLI `--theme light|dark`.
- Trạng thái cần xem → `<screen>/scenarios.rs`. CLI: `--scenario <tên>`, `--gallery`, `--list`, `--size WxH`, `--theme`, `--screen <tên>`, `--data <file.json>`.
- Lưu: `TodoStore::open(JsonFile)` ở `<data dir>/<appId>/todos.json`; lỗi lưu → `TodoModel::failed` (toast icon cảnh báo), xoá lỗi → `delete_failed` (hàng hiện lại).
- Bố cục: `AppShell` một cột (thanh trên + tiêu đề + chip + danh sách). < 860px chỉ giảm lề; tối thiểu 640×520 (token `layout`). Sidebar (`AppShell::sidebar`) dành cho khi có danh sách do người dùng tạo.
