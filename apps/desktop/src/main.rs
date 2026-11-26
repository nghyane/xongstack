//! Desktop app (Windows / macOS / Linux) built with GPUI via `gpui-kit`.
//!
//! Desktop depends on `app_core` directly: no FFI, no tokio. Core streams are plain
//! `futures` streams and are polled on GPUI's own executor.

mod theme;
mod todo_screen;
mod tokens;

use std::sync::Arc;

use app_core::TodoStore;
use gpui_kit::*;

fn main() {
    gpui_kit::application()
        .with_assets(theme::AppAssets)
        .run(|cx: &mut App| {
            gpui_kit::init(cx);
            theme::load_fonts(cx);
            todo_screen::bind_keys(cx);

            // In a real app this would be your session / dependency container.
            let store = Arc::new(TodoStore::new());
            for title in [
                "Đọc kiến trúc Element X",
                "Viết Rust core trước",
                "Hoàn thiện giao diện desktop",
            ] {
                store.add(title).expect("seed data is valid");
            }

            // A couple of finished / starred items so every smart list has content.
            let seeded = store.items();
            store.toggle(seeded[0].id).expect("seeded");
            store.toggle_important(seeded[1].id).expect("seeded");

            let options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Việc cần làm".into()),
                    ..Default::default()
                }),
                window_bounds: Some(WindowBounds::centered(size(px(1100.), px(740.)), cx)),
                window_min_size: Some(size(px(640.), px(520.))),
                ..Default::default()
            };
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| todo_screen::TodoScreen::new(store, window, cx))
            })
            .expect("failed to open window");
            cx.activate(true);
        });
}
