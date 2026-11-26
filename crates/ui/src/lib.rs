//! `app_ui` — the desktop design system.
//!
//! Layers (see docs/ARCHITECTURE.md):
//!   tokens.rs   generated from design/tokens.json — never edit
//!   theme.rs    private: palette, fonts, the surface/stroke primitives
//!   components  the only public way to draw: semantic variants, no colours or sizes
//!   gallery     every component in every state (`app_desktop --gallery`)
//!
//! Screens import `app_ui::*` and compose components. They cannot reach the palette,
//! so a screen cannot invent a colour, border or shadow.

mod components;
pub mod gallery;
mod theme;
mod tokens;

pub use components::*;
pub use gpui_kit::assets::IconName;
pub use theme::motion;

use gpui_kit::*;

/// Call once at startup, before opening windows.
pub fn init(cx: &mut App) {
    gpui_kit::init(cx);
    theme::load_fonts(cx);
    theme::sync_component_theme(cx);
}

/// Asset source: Lucide icons plus the design system's own icons.
pub fn assets() -> impl AssetSource {
    theme::AppAssets
}

/// Keeps gpui-component widgets (text input, tooltips) in the palette; call when a
/// window opens.
pub fn sync_window(window: &mut Window, cx: &mut App) {
    theme::sync_component_theme(cx);
    window.refresh();
}
