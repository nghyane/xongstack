//! Design system for the desktop app. Mirrors `design/tokens.json` — change tokens there first.

use std::borrow::Cow;

use gpui_kit::*;

pub const FONT_FAMILY: &str = "Inter";

/// Registers the bundled Inter font (SIL OFL, `design/fonts/Inter`).
pub fn load_fonts(cx: &mut App) {
    let fonts: Vec<Cow<'static, [u8]>> = vec![
        Cow::Borrowed(include_bytes!(
            "../../../design/fonts/Inter/Inter-Regular.ttf"
        )),
        Cow::Borrowed(include_bytes!(
            "../../../design/fonts/Inter/Inter-Medium.ttf"
        )),
        Cow::Borrowed(include_bytes!(
            "../../../design/fonts/Inter/Inter-SemiBold.ttf"
        )),
        Cow::Borrowed(include_bytes!("../../../design/fonts/Inter/Inter-Bold.ttf")),
    ];
    cx.text_system()
        .add_fonts(fonts)
        .expect("failed to load Inter");
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appearance {
    Light,
    Dark,
}

/// Color tokens (`color.light` / `color.dark` in tokens.json).
#[derive(Clone, Copy)]
pub struct Palette {
    pub background: Hsla,
    pub sidebar: Hsla,
    pub surface: Hsla,
    pub surface_hover: Hsla,
    pub border: Hsla,
    pub border_strong: Hsla,
    pub text_primary: Hsla,
    pub text_secondary: Hsla,
    pub text_tertiary: Hsla,
    pub accent: Hsla,
    pub accent_hover: Hsla,
    pub accent_soft: Hsla,
    pub on_accent: Hsla,
    pub success: Hsla,
    pub danger: Hsla,
    pub star: Hsla,
}

fn hex(v: u32) -> Hsla {
    rgb(v).into()
}

impl Palette {
    pub fn for_appearance(appearance: Appearance) -> Self {
        match appearance {
            Appearance::Light => Self {
                background: hex(0xF7F7F8),
                sidebar: hex(0xF0F0F3),
                surface: hex(0xFFFFFF),
                surface_hover: hex(0xF7F7FA),
                border: hex(0xE6E6EB),
                border_strong: hex(0xD4D4DB),
                text_primary: hex(0x17171C),
                text_secondary: hex(0x62626E),
                text_tertiary: hex(0x9C9CA8),
                accent: hex(0x5B5BD6),
                accent_hover: hex(0x4F4FC4),
                accent_soft: hex(0xEDEDFC),
                on_accent: hex(0xFFFFFF),
                success: hex(0x2F9E6E),
                danger: hex(0xE5484D),
                star: hex(0xF5A524),
            },
            Appearance::Dark => Self {
                background: hex(0x0F0F12),
                sidebar: hex(0x141418),
                surface: hex(0x19191E),
                surface_hover: hex(0x202027),
                border: hex(0x27272E),
                border_strong: hex(0x36363F),
                text_primary: hex(0xEDEDF2),
                text_secondary: hex(0xA3A3AF),
                text_tertiary: hex(0x6C6C78),
                accent: hex(0x7B7BF0),
                accent_hover: hex(0x8D8DF5),
                accent_soft: hex(0x23233D),
                on_accent: hex(0xFFFFFF),
                success: hex(0x3DBF85),
                danger: hex(0xF2555A),
                star: hex(0xF7B547),
            },
        }
    }
}

/// Radius tokens.
pub mod radius {
    use gpui_kit::{Pixels, px};
    pub const SM: Pixels = px(6.);
    pub const MD: Pixels = px(10.);
    pub const LG: Pixels = px(14.);
}

/// Type scale (`type` in tokens.json): size / line height / weight.
pub trait TypeScale: Styled + Sized {
    fn type_style(self, size: f32, line: f32, weight: FontWeight) -> Self {
        self.text_size(px(size))
            .line_height(px(line))
            .font_weight(weight)
    }
    fn t_display(self) -> Self {
        self.type_style(28., 34., FontWeight::BOLD)
    }
    fn t_title(self) -> Self {
        self.type_style(17., 24., FontWeight::SEMIBOLD)
    }
    fn t_body(self) -> Self {
        self.type_style(15., 22., FontWeight::NORMAL)
    }
    fn t_callout(self) -> Self {
        self.type_style(13., 18., FontWeight::MEDIUM)
    }
    fn t_caption(self) -> Self {
        self.type_style(12., 16., FontWeight::NORMAL)
    }
    fn t_overline(self) -> Self {
        self.type_style(11., 16., FontWeight::SEMIBOLD)
    }
}

impl<T: Styled> TypeScale for T {}
