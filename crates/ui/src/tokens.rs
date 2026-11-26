//! Design tokens. The same names and values live in apps/ios/.../DesignTokens.swift and
//! apps/android/.../DesignTokens.kt: change all three together. Meaning: docs/DESIGN.md.
#![allow(dead_code)]

pub const FONT_FAMILY: &str = "Be Vietnam Pro";

/// Colour roles (0xRRGGBBAA). Same roles in every theme; meaning in docs/DESIGN.md.
#[derive(Clone, Copy)]
pub struct ColorTokens {
    pub canvas: u32,
    pub surface: u32,
    pub raised: u32,
    pub hover: u32,
    pub canvas_hover: u32,
    pub selected: u32,
    pub border: u32,
    pub text: u32,
    pub text_secondary: u32,
    pub text_tertiary: u32,
    pub icon: u32,
    pub control: u32,
    pub accent: u32,
    pub accent_text: u32,
    pub on_accent: u32,
    pub focus_ring: u32,
    pub star: u32,
    pub danger: u32,
    pub scrim: u32,
    pub brand: u32,
    pub on_brand: u32,
    pub done: u32,
    pub on_done: u32,
    pub star_fill: u32,
    pub danger_fill: u32,
    pub on_fill: u32,
}

/// One layer of a box shadow.
#[derive(Clone, Copy)]
pub struct ShadowToken {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: u32,
}

#[derive(Clone, Copy)]
pub struct ThemeTokens {
    pub colors: ColorTokens,
    /// Floating layers (toast, palette, menus, composer).
    pub overlay_shadow: &'static [ShadowToken],
    /// The content panel: a 1px ring instead of a border.
    pub panel_shadow: &'static [ShadowToken],
}

pub const LIGHT: ThemeTokens = ThemeTokens {
    colors: ColorTokens {
        canvas: 0xF7F7F8FF,
        surface: 0xFFFFFFFF,
        raised: 0xFFFFFFFF,
        hover: 0xF4F4F5FF,
        canvas_hover: 0xEDEDEFFF,
        selected: 0xEDEDEFFF,
        border: 0xE7E7EAFF,
        text: 0x18181BFF,
        text_secondary: 0x6B6B74FF,
        text_tertiary: 0x8E8E97FF,
        icon: 0x71717AFF,
        control: 0x82828BFF,
        accent: 0x18181BFF,
        accent_text: 0x18181BFF,
        on_accent: 0xFFFFFFFF,
        focus_ring: 0x18181B1F,
        star: 0xB47200FF,
        danger: 0xD1343FFF,
        scrim: 0x18181B33,
        brand: 0x2C7A5AFF,
        on_brand: 0xFFFFFFFF,
        done: 0x2C7A5AFF,
        on_done: 0xFFFFFFFF,
        star_fill: 0xA35F00FF,
        danger_fill: 0xC42B36FF,
        on_fill: 0xFFFFFFFF,
    },
    overlay_shadow: &[
        ShadowToken {
            x: 0.0,
            y: 0.0,
            blur: 0.0,
            spread: 1.0,
            color: 0x18181B0F,
        },
        ShadowToken {
            x: 0.0,
            y: 2.0,
            blur: 4.0,
            spread: 0.0,
            color: 0x18181B0A,
        },
        ShadowToken {
            x: 0.0,
            y: 12.0,
            blur: 32.0,
            spread: -8.0,
            color: 0x18181B29,
        },
    ],
    panel_shadow: &[
        ShadowToken {
            x: 0.0,
            y: 0.0,
            blur: 0.0,
            spread: 1.0,
            color: 0x18181B0D,
        },
        ShadowToken {
            x: 0.0,
            y: 1.0,
            blur: 2.0,
            spread: 0.0,
            color: 0x18181B0A,
        },
    ],
};

pub const DARK: ThemeTokens = ThemeTokens {
    colors: ColorTokens {
        canvas: 0x09090BFF,
        surface: 0x111113FF,
        raised: 0x19191CFF,
        hover: 0x1B1B1EFF,
        canvas_hover: 0x151517FF,
        selected: 0x232327FF,
        border: 0x232327FF,
        text: 0xEDEDEFFF,
        text_secondary: 0xA1A1AAFF,
        text_tertiary: 0x71717AFF,
        icon: 0x8B8B94FF,
        control: 0x71717AFF,
        accent: 0xEDEDEFFF,
        accent_text: 0xEDEDEFFF,
        on_accent: 0x111113FF,
        focus_ring: 0xEDEDEF1F,
        star: 0xF2B33DFF,
        danger: 0xFF6B6BFF,
        scrim: 0x00000099,
        brand: 0x2C7A5AFF,
        on_brand: 0xFFFFFFFF,
        done: 0x4FAE86FF,
        on_done: 0x0B1A12FF,
        star_fill: 0xA35F00FF,
        danger_fill: 0xC42B36FF,
        on_fill: 0xFFFFFFFF,
    },
    overlay_shadow: &[
        ShadowToken {
            x: 0.0,
            y: 0.0,
            blur: 0.0,
            spread: 1.0,
            color: 0xFFFFFF12,
        },
        ShadowToken {
            x: 0.0,
            y: 16.0,
            blur: 40.0,
            spread: -8.0,
            color: 0x000000B3,
        },
    ],
    panel_shadow: &[ShadowToken {
        x: 0.0,
        y: 0.0,
        blur: 0.0,
        spread: 1.0,
        color: 0xFFFFFF0D,
    }],
};

/// Type roles: (size, line height, weight).
pub mod typescale {
    pub const DISPLAY: (f32, f32, u16) = (28.0, 34.0, 600);
    pub const HEADLINE: (f32, f32, u16) = (17.0, 24.0, 600);
    pub const BODY: (f32, f32, u16) = (15.0, 22.0, 400);
    pub const CALLOUT: (f32, f32, u16) = (14.0, 20.0, 400);
    pub const CALLOUT_STRONG: (f32, f32, u16) = (14.0, 20.0, 500);
    pub const CAPTION: (f32, f32, u16) = (12.0, 16.0, 400);
    pub const CAPTION_STRONG: (f32, f32, u16) = (12.0, 16.0, 500);
}

pub mod radius {
    pub const XS: f32 = 6.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 10.0;
    pub const LG: f32 = 16.0;
    pub const FULL: f32 = 999.0;
}

/// Keylines and sizes (px). Text keyline = ROW_PAD + LEADING + GAP.
pub mod layout {
    pub const WINDOW_GAP: f32 = 8.0;
    pub const MIN_WIDTH: f32 = 640.0;
    pub const MIN_HEIGHT: f32 = 520.0;
    pub const COMPACT_BREAK: f32 = 860.0;
    pub const SIDEBAR: f32 = 232.0;
    pub const SIDEBAR_COMPACT: f32 = 60.0;
    pub const SIDEBAR_PAD: f32 = 12.0;
    pub const NAV_ROW: f32 = 32.0;
    pub const CONTENT_MAX: f32 = 680.0;
    pub const CONTENT_PAD: f32 = 40.0;
    pub const CONTENT_PAD_COMPACT: f32 = 20.0;
    pub const HEADER_TOP: f32 = 56.0;
    pub const SECTION_GAP: f32 = 24.0;
    pub const ROW: f32 = 44.0;
    pub const GROUP_ROW: f32 = 36.0;
    pub const ROW_PAD: f32 = 10.0;
    pub const LEADING: f32 = 20.0;
    pub const GAP: f32 = 12.0;
    pub const TIGHT: f32 = 4.0;
    pub const STACK: f32 = 8.0;
    pub const CONTROL: f32 = 28.0;
    pub const BUTTON: f32 = 32.0;
    pub const BUTTON_SM: f32 = 28.0;
    pub const KBD: f32 = 20.0;
    pub const CHECKBOX: f32 = 20.0;
    pub const ICON: f32 = 16.0;
    pub const ICON_SM: f32 = 14.0;
    pub const RING: f32 = 16.0;
    pub const EMPTY_ICON: f32 = 52.0;
    pub const COMPOSER: f32 = 52.0;
    pub const DOCK_BOTTOM: f32 = 20.0;
    pub const TOAST: f32 = 44.0;
    pub const PALETTE: f32 = 600.0;
    pub const PALETTE_TOP: f32 = 120.0;
    pub const PALETTE_INPUT: f32 = 52.0;
    pub const PALETTE_ROW: f32 = 40.0;
    pub const PALETTE_MAX_ROWS: f32 = 8.0;
    pub const TOOLBAR: f32 = 56.0;
    pub const PAGE_TOP: f32 = 24.0;
    pub const CHIP: f32 = 32.0;
    pub const HEADER_GAP: f32 = 20.0;
    pub const SEARCH: f32 = 240.0;
}

/// Icon size and the one stroke weight (px); the set itself: `icons.rs`, assets/icons.
pub mod icon {
    pub const SIZE: f32 = 16.0;
    pub const STROKE: f32 = 1.5;
    pub const CHECK_SIZE: f32 = 12.0;
    pub const CHECK_STROKE: f32 = 1.75;
}

pub mod motion {
    pub const FAST_MS: u64 = 120;
    pub const BASE_MS: u64 = 200;
    pub const SLOW_MS: u64 = 320;
    pub const EASE_STANDARD: [f32; 4] = [0.2, 0.0, 0.0, 1.0];
    pub const EASE_DECELERATE: [f32; 4] = [0.05, 0.7, 0.1, 1.0];
    pub const EASE_ACCELERATE: [f32; 4] = [0.3, 0.0, 0.8, 0.15];
}
