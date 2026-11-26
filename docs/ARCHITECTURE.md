# Kiến trúc

## Thư mục

```
crates/                  Rust dùng chung
  core/                  logic + state + lưu (storage.rs) — không UI, không FFI
  ffi/                   bọc core cho Swift/Kotlin (uniffi, tokio, TaskHandle)
  uniffi-bindgen/        công cụ sinh binding
  ui/                    design system desktop (GPUI): tokens · theme riêng tư → components → gallery · assets/icons
apps/
  desktop/               app GPUI
    src/app.rs           gốc cửa sổ: giữ các màn hình, Route (--screen)
    src/commands.rs      mọi lệnh: nhãn, icon, phím, khi nào dùng được
    src/scenarios.rs     sổ đăng ký scenario của mọi màn hình
    src/project.rs       tên + appId (cùng giá trị với iOS/Android)
    src/todo/            một màn hình: model · view · view_tests · scenarios
  ios/                   SwiftUI: Services (proxy) → Screens (ViewModel → View) · Other (DS) · Generated
  android/               Compose: core (repository) · app (Presenter → View · designsystem)
design/                  tài sản thiết kế: brand/ · fonts/ · screenshots/
scripts/                 build iOS/Android · sinh binding · cài Android SDK · test-all · Kotlin JVM
tools/                   mắt của agent: snap.py (ảnh mọi scenario) · capture-motion.py (GIF)
tests/                   Kotlin JVM (binding + lớp bọc, thư viện Rust thật)
spec/screens/            hành vi từng màn hình (phím, motion, co giãn, lưu)
docs/                    ARCHITECTURE · DESIGN · BRAND · DECISIONS
.claude/skills/          cách làm việc + thiết kế/kiến trúc/đánh giá UI (dùng được cho dự án khác)
```

Quyết định nằm ở `crates/core` (rule), `docs/DESIGN.md` + token (giao diện), `spec/` (hành vi); `crates/ui` và `apps/*` hiện thực chúng. Chỉ binding là sinh ra (`scripts/gen-bindings.sh`); mọi thứ khác là code bình thường, sửa thẳng.

## Các lớp

```
token cùng tên: tokens.rs · DesignTokens.swift · DesignTokens.kt
                                         │
crates/core ── logic, state, lưu ─┐      ▼
     │                            │   crates/ui (design system desktop)
     │ crates/ffi (uniffi)        │      theme (riêng tư) → components (công khai) → gallery
     ▼                            ▼      │
apps/ios · apps/android      apps/desktop ◄┘
                               app.rs → <screen>/view.rs ← <screen>/model.rs (không GPUI, có test)
                               commands.rs · scenarios.rs ← <screen>/scenarios.rs
```

Mỗi lớp chỉ phụ thuộc lớp dưới. Một thay đổi chạm **một** lớp nếu nó thuộc về lớp đó.

| Lớp | Chứa | Không chứa |
|---|---|---|
| `crates/core` | State, rule nghiệp vụ (validate tên, hoàn tác `Removal`), snapshot + `VectorDiff`, lưu qua `TodoStorage` | UI, FFI, async runtime |
| `crates/ffi` | Bọc mỏng: type mirror, map lỗi, `TaskHandle`, tokio | Logic |
| `crates/ui/src/tokens.rs` (+ `DesignTokens.swift`, `DesignTokens.kt`) | Vai trò màu cho **sáng và tối**, bóng lớp nổi, chữ, bo góc, keyline, motion, icon — cùng tên ở ba nền tảng | — |
| `crates/ui/src/theme.rs` | `Theme` (global: chế độ System/Light/Dark, appearance, màu), vai trò chữ, `line()`, lớp nổi, vòng focus, motion. **Riêng tư** | Nội dung |
| `crates/ui/src/components/` | Component theo *ý nghĩa*: `Button::primary`, `ListRow`, `CommandPalette`… | Tham số màu/cỡ, tên app |
| `apps/desktop/src/app.rs` | Màn hình nào đang hiện; giữ các màn hình | Nội dung màn hình |
| `apps/desktop/src/commands.rs` | Bảng lệnh: nhãn theo trạng thái, icon, nhóm, phím, `enabled`, tìm không dấu | Cách vẽ |
| `apps/desktop/src/<screen>/model.rs` | Lọc, nhóm, chọn, sửa tên, animate gì, xoá/hoàn tác, lỗi, copy | Kiểu GPUI, đồng hồ |
| `apps/desktop/src/<screen>/view.rs` | Nối store ↔ model ↔ cửa sổ; focus, timer, phím; ghép component | Style, rule |
| `apps/desktop/src/<screen>/scenarios.rs` | Trạng thái đặt tên để chụp / review | — |

**Màn hình không thể tự vẽ màu**: `theme` là module riêng của `crates/ui`, màn hình chỉ thấy component. Thiếu kiểu hiển thị → thêm/sửa component, không style tại chỗ.

## Luồng dữ liệu (mọi nền tảng)

1. Màn hình `subscribe` → snapshot + stream diff, lấy nguyên tử.
2. Người dùng thao tác → **một lệnh** (`Command`) → method của core. UI không tự sửa danh sách.
3. Core làm thay đổi trong **một transaction**, **lưu trước** (`TodoStorage::save`), lưu được mới commit: người nghe nhận cả thay đổi trong một lô diff. Lỗi thì trả `TodoError::Storage`, bỏ transaction, không gì thay đổi.
4. Model xem diff **trước khi** áp để quyết định animate → áp → vẽ lại.
5. Việc cần thời gian (settle, commit sau animation xoá, tự đóng toast) là `Effect`/timer ở view.

Phím tắt, bảng lệnh (Ctrl K), menu chuột phải và nút đều gọi `TodoScreen::run(Command)` — một chỗ xử lý.

## Lưu dữ liệu

`TodoStore::new()` chỉ trong bộ nhớ (test, scenario, preview). `TodoStore::open(JsonFile::new(path))` đọc file và lưu sau mọi thay đổi; FFI: `TodoService.open(path)`.
- File JSON có `version` và `next_id` (id không bao giờ dùng lại, kể cả sau khi xoá việc mới nhất rồi mở lại); phiên bản khác hoặc file hỏng → **lỗi, không xoá**. Ghi nguyên tử (file tạm, fsync, rename, fsync thư mục).
- Mở file là giữ khoá `<file>.lock`: cửa sổ thứ hai nhận lỗi "đang mở ở cửa sổ khác" (chạy trong bộ nhớ, báo người dùng) thay vì ghi đè nhau.
- Định dạng file là `Record` riêng trong `storage.rs`, tách khỏi `Todo`: đổi `Todo` không làm hỏng file cũ; đổi định dạng thì tăng `FORMAT_VERSION` và chuyển đổi ở đó.
- Muốn SQLite / đồng bộ: implement `TodoStorage`, không ai khác phải đổi.

## Theme

`app_ui::init(ThemeMode)` cài theme; `attach_window` theo dõi sáng/tối của hệ điều hành; `set_theme_mode` đổi lúc chạy (lệnh "Giao diện …", nút ☀/☾ trên thanh trên). Component đọc `Theme::colors(cx)` khi vẽ, nên đổi theme là vẽ lại, không cần code riêng.

## Muốn đổi… thì sửa ở đâu

| Thay đổi | Sửa | Kiểm |
|---|---|---|
| Tên app, appId, package | `project.rs`; `project.yml`; Android `applicationId`, `strings.xml`, package Kotlin + `uniffi.toml` | build 3 nền tảng, nhìn thanh trên |
| Màu, bo góc, cỡ, khoảng cách, duration | token cùng tên ở `tokens.rs`, `DesignTokens.swift`, `DesignTokens.kt` | chụp, nhìn cả hai theme |
| Thêm / đổi icon (cả 3 nền tảng) | SVG Lucide nét 2.25 → `crates/ui/assets/icons` + `icons.rs`; `ic_*.xml`; imageset iOS | chụp gallery, nhìn icon mới cạnh bộ cũ |
| Thêm một theme | một `ThemeTokens` mới (cùng vai trò) + `Appearance` | chụp mọi scenario ở theme đó, nhìn tương phản |
| Một loại phần tử trông thế nào | `crates/ui/src/components/<x>.rs` | `snap.py gallery` + scenario |
| Loại phần tử mới | component + `gallery.rs` + bảng trong `docs/DESIGN.md` | `snap.py gallery` |
| Màn hình mới (desktop) | thư mục như `todo/` + `Route` trong `app.rs` (bên dưới) | `cargo test -p app_desktop`, chụp, nhìn |
| Lệnh / phím tắt mới | `commands.rs` (một mục) + nhánh trong `TodoScreen::run` + `bind_keys` | `cargo test -p app_desktop` (có test tương tác) |
| Hành vi màn hình | `<screen>/model.rs` + test cùng file | `cargo test -p app_desktop` |
| Bố cục màn hình | `<screen>/view.rs` | `snap.py` |
| Rule nghiệp vụ, dữ liệu lưu | `crates/core` + test → FFI → 3 UI | `cargo test`, `scripts/test-kotlin-jvm.sh` |
| Trạng thái cần review | một mục trong `<screen>/scenarios.rs` | `snap.py <tên>` |

## Thêm một màn hình (desktop)

1. `spec/screens/<tên>.md`: mục đích, hành vi, phím, trạng thái cần chụp.
2. `src/<tên>/`: `model.rs` (state + quyết định, không GPUI, có test), `view.rs` (chỉ ghép component `app_ui`), `scenarios.rs` (trạng thái đặt tên: có dữ liệu, trống, lỗi, hẹp), `mod.rs`.
3. `main.rs`: `mod <tên>;` · `app.rs`: một biến thể `Route` + một trường + một nhánh `render` · `scenarios.rs`: nối `<tên>::scenarios::ALL`.
4. `--screen <tên>` để mở; chụp các scenario, nhìn hai theme. Cách đi tới màn hình (lệnh trong bảng lệnh, mục sidebar) là quyết định sản phẩm: control đó đặt `route` của `AppRoot` rồi `cx.notify()`.

## iOS / Android

Cùng ba tầng theo pattern Element X, cùng token (cùng tên với desktop):
- **iOS**: binding là framework riêng `AppCoreFFI` (không theo `@MainActor` mặc định của app) → proxy (`Services/`) bọc FFI → `ViewModel` (`@Observable`, `send`) → View; style qua `DS` (`DesignTokens.swift`, màu tự đổi sáng/tối) + `DesignSystem.swift`; `#Preview` sáng/tối đóng vai gallery. Dữ liệu: `TodoServiceProxy.persistent()` (Application Support).
- **Android**: `core` (repository bọc FFI) → `Presenter` (`present(): State`) → View stateless; `AppTheme` chọn `LightColors`/`DarkColors`; `@Preview` sáng/tối. Dữ liệu: `openService(filesDir/todos.json)`.

iOS chưa build trong môi trường này (cần macOS). Android build, unit test Presenter và ảnh màn hình (Robolectric, sáng + tối) chạy trên Linux sau `scripts/setup-android-sdk.sh` (lệnh: `apps/android/AGENTS.md`); chưa chạy trên emulator/máy thật. Lớp Kotlin core chạy test trên JVM.

## Giới hạn hiện tại

Các chỗ dưới đây là phần **chưa có**, không phải phần phải đập đi. Mỗi mục có chỗ sẵn để thêm.

| Chưa có | Thành vấn đề khi | Thêm ở đâu |
|---|---|---|
| Điều hướng giữa màn hình (chỉ có `Route` + `--screen`); `Todo` chỉ có tên, xong, quan trọng | thêm danh sách, hạn, ghi chú | core thêm field/kiểu (+ `FORMAT_VERSION`) → FFI → 3 UI. Desktop: `AppShell::sidebar` hoặc một lệnh đổi `route` của `AppRoot` |
| Build iOS thật | trước bản iOS đầu tiên | job `ios` trong `.github/workflows/ci.yml`, hoặc máy có Xcode |
| Đa ngôn ngữ: chuỗi tiếng Việt viết thẳng trong `model.rs`, `commands.rs`, view mobile | cần ngôn ngữ thứ hai | gom về một module chuỗi mỗi nền tảng (String Catalog, `strings.xml`, Fluent) |
| `todo/view.rs` ~840 dòng | màn hình thêm phần mới | tách `composer.rs`, `list.rs`, `palette.rs` trong `todo/` |
| Bảng lệnh, thanh trên thuộc màn hình todo | màn hình thứ hai cần chúng | chuyển lên `app.rs`; màn hình chỉ góp lệnh của mình |
| Lưu ngoài luồng chính: mỗi thay đổi ghi file JSON đồng bộ, trên luồng gọi (mobile: luồng giao diện) | danh sách lớn, bộ nhớ chậm, storage qua mạng | API async ở FFI (như `import_samples`), hoặc một hàng đợi trong proxy/repository; giao diện đã nhận thay đổi qua diff nên không phải đổi |

GPUI / gpui-kit đổi API nhanh, nhưng chỉ `crates/ui`, `app.rs` và các `view.rs` chạm vào nó; `core`, `model.rs`, `commands.rs` không phụ thuộc GPUI.
