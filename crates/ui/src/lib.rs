//! `app_ui` — the desktop design system (docs/DESIGN.md).
//!
//!   tokens.rs   generated from design/tokens.json — never edit
//!   theme.rs    private: colour roles per appearance, text roles, keylines, primitives
//!   components  the only public way to draw: variants and states, no colours or sizes
//!   gallery     every component in every state (`app_desktop --gallery`)
//!
//! Screens compose components; they cannot reach a colour.

mod components;
pub mod gallery;
mod theme;
mod tokens;

pub use components::*;
pub use gpui_kit::assets::IconName;
pub use gpui_kit::component::menu::PopupMenu;
pub use theme::{Appearance, ThemeMode, layout, motion};

use gpui_kit::*;

/// Call once at startup, before opening windows.
pub fn init(mode: ThemeMode, cx: &mut App) {
    gpui_kit::init(cx);
    theme::load_fonts(cx);
    theme::init_theme(mode, cx);
}

/// Asset source: Lucide icons plus the design system's own icons.
pub fn assets() -> impl AssetSource {
    theme::AppAssets
}

/// Call when a window opens: resolves `ThemeMode::System` against the window and keeps
/// following the OS appearance. Keep the returned subscription alive with the view.
pub fn attach_window(window: &mut Window, cx: &mut App) -> Subscription {
    theme::sync_window(window, cx);
    window.observe_window_appearance(theme::sync_window)
}

/// Switch light / dark / system at runtime.
pub fn set_theme_mode(mode: ThemeMode, window: &mut Window, cx: &mut App) {
    theme::set_mode(mode, window, cx);
}

pub fn theme_mode(cx: &App) -> ThemeMode {
    theme::Theme::of(cx).mode
}
