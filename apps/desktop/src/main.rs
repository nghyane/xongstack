//! Desktop app (Windows / macOS / Linux) built with GPUI via `gpui-kit`.
//!
//! Desktop depends on `app_core` directly: no FFI, no tokio. Core streams are plain
//! `futures` streams and are polled on GPUI's own executor.

mod todo_screen;

use std::sync::Arc;

use app_core::TodoStore;
use gpui_kit::*;

fn main() {
    gpui_kit::application().run(|cx: &mut App| {
        gpui_kit::init(cx);

        // In a real app this would be your session / dependency container.
        let store = Arc::new(TodoStore::new());
        for title in [
            "Read Element X architecture",
            "Write the core first",
            "Ship desktop",
        ] {
            store.add(title).expect("seed data is valid");
        }

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(size(px(520.), px(640.)), cx)),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| todo_screen::TodoScreen::new(store, window, cx))
        })
        .expect("failed to open window");
        cx.activate(true);
    });
}
