//! `app_ui` — the desktop design system (docs/DESIGN.md).
//!
//!   tokens.rs   design tokens (same names in iOS DesignTokens.swift, Android DesignTokens.kt)
//!   theme.rs    private: colour roles per appearance, text roles, keylines, primitives
//!   components  the only public way to draw: variants and states, no colours or sizes
//!   gallery     every component in every state (`app_desktop --gallery`)
//!
//! Screens compose components; they cannot reach a colour.

mod components;
pub mod gallery;
mod icons;
mod theme;
mod tokens;

pub use components::*;
pub use gpui_kit::component::menu::PopupMenu;
pub use icons::IconName;
pub use theme::{Appearance, ThemeMode, layout, motion};

use gpui_kit::*;

/// Call once at startup, before opening windows.
pub fn init(mode: ThemeMode, cx: &mut App) {
    gpui_kit::init(cx);
    theme::load_fonts(cx);
    theme::init_theme(mode, cx);
}

/// Asset source: the xong icon set (`icons.rs`, assets/icons), then gpui-kit's own assets
/// (used internally by gpui-component widgets).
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

/// gpui-component widgets (context menu, …) draw icons through this trait: they get the
/// xong set too, so no third icon style leaks into the app.
impl gpui_kit::assets::IconNamed for IconName {
    fn path(self) -> SharedString {
        IconName::path(self).into()
    }
}
