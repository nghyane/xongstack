//! Interaction tests: the real `TodoScreen` in a headless GPUI window, driven by key
//! events through the real key map. They catch what model tests and screenshots cannot:
//! which element receives a keystroke.

use std::sync::Arc;

use app_core::TodoStore;
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Entity, InputEvent as _, KeyDownEvent,
    KeyUpEvent, Keystroke, Point, TestAppContext, Window, WindowBounds, WindowOptions, px, size,
};

use super::{TodoScreen, bind_keys};

/// Typing and key presses through the real key map (same steps as gpui-kit's test helpers).
trait Keyboard {
    fn frame(&mut self, cx: &mut App);
    /// Types text into whatever has focus, one character at a time.
    fn input(&mut self, text: &str, cx: &mut App);
    /// Presses a named key ("enter", "space", "s").
    fn press(&mut self, key: &str, cx: &mut App);
}

impl Keyboard for Window {
    fn frame(&mut self, cx: &mut App) {
        self.refresh();
        self.draw(cx).clear(cx);
    }
    fn input(&mut self, text: &str, cx: &mut App) {
        self.frame(cx);
        for ch in text.chars() {
            let text = ch.to_string();
            let mut key = Keystroke::parse(&text).expect("a character is a keystroke");
            key.key_char = Some(text);
            self.dispatch_keystroke(key, cx);
            self.frame(cx);
        }
    }
    fn press(&mut self, key: &str, cx: &mut App) {
        let key = Keystroke::parse(key).expect("valid key");
        self.frame(cx);
        let key = if matches!(key.key.as_str(), "enter" | "tab") {
            // Bindings only; no text for Enter (it would add a newline).
            self.dispatch_event(
                KeyDownEvent {
                    keystroke: key.clone(),
                    is_held: false,
                    prefer_character_input: false,
                }
                .to_platform_input(),
                cx,
            );
            key
        } else {
            let key = key.with_simulated_ime();
            self.dispatch_keystroke(key.clone(), cx);
            key
        };
        self.dispatch_event(KeyUpEvent { keystroke: key }.to_platform_input(), cx);
        self.frame(cx);
    }
}

fn open(
    cx: &mut TestAppContext,
    titles: &[&str],
) -> (AnyWindowHandle, Entity<TodoScreen>, Arc<TodoStore>) {
    let store = Arc::new(TodoStore::new());
    for t in titles {
        store.add(t).unwrap();
    }
    let for_screen = store.clone();
    let (window, screen) = cx.update(|cx| {
        app_ui::init(app_ui::ThemeMode::Light, cx);
        bind_keys(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds {
                origin: Point::default(),
                size: size(px(1120.), px(760.)),
            })),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| TodoScreen::new(for_screen, window, cx))
        })
        .expect("open test window")
    });
    (window, screen, store)
}

fn titles(store: &TodoStore) -> Vec<String> {
    store.items().iter().map(|t| t.title.clone()).collect()
}

/// Regression: "s", "n", "j", "k" and space are list shortcuts. They used to fire while
/// typing in the composer (it sits inside the list's key context): "Mua sua" became "Muaua".
#[gpui::test]
fn typing_in_the_composer_keeps_every_character(cx: &mut TestAppContext) {
    let (window, screen, store) = open(cx, &[]);
    cx.update_window(window, |_, window, cx| {
        screen.update(cx, |s, cx| {
            s.composer.update(cx, |i, cx| i.focus(window, cx))
        });
        window.input("sửa xe năm nay jk", cx);
        window.press("enter", cx);
    })
    .unwrap();
    assert_eq!(titles(&store), ["sửa xe năm nay jk"]);
}

#[gpui::test]
fn typing_in_the_row_editor_keeps_every_character(cx: &mut TestAppContext) {
    let (window, screen, store) = open(cx, &["Mua sữa"]);
    let id = store.items()[0].id;
    cx.update_window(window, |_, window, cx| {
        screen.update(cx, |s, cx| {
            s.focus_list(window, cx);
            s.model.select(id);
            s.begin_edit(window, cx);
        });
        window.input(" sáng nay", cx);
        window.press("enter", cx);
    })
    .unwrap();
    assert_eq!(titles(&store), ["Mua sữa sáng nay"]);
}

#[gpui::test]
fn list_shortcuts_work_when_the_list_has_focus(cx: &mut TestAppContext) {
    let (window, screen, store) = open(cx, &["a", "b"]);
    let first = store.items()[0].id;
    cx.update_window(window, |_, window, cx| {
        screen.update(cx, |s, cx| {
            s.focus_list(window, cx);
            s.model.select(first);
        });
        window.press("s", cx);
        window.press("space", cx);
        // "n" moves focus to the composer; the next characters land there, without the "n".
        window.press("n", cx);
        window.input("c", cx);
        window.press("enter", cx);
    })
    .unwrap();
    let items = store.items();
    assert!(items[0].important, "s stars the selected task");
    assert!(items[0].done, "space ticks it");
    assert_eq!(titles(&store), ["a", "b", "c"]);
}
