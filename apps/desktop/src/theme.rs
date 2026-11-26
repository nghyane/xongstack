//! Design system for the desktop app.
//!
//! Values come from `tokens.rs`, generated from `design/tokens.json` by
//! `scripts/gen-tokens.py`. Never hard-code a color, duration or radius in a screen.

use std::{borrow::Cow, sync::OnceLock, time::Duration};

use gpui_kit::*;

use crate::tokens::{self, ColorTokens, surface};

pub const FONT_FAMILY: &str = tokens::FONT_BODY;
/// Editorial serif for display titles (Playfair Display, full Vietnamese coverage).
pub const FONT_DISPLAY: &str = tokens::FONT_DISPLAY;

/// Registers the bundled fonts (SIL OFL): Inter (UI) and Playfair Display (titles).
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
        Cow::Borrowed(include_bytes!(
            "../../../design/fonts/PlayfairDisplay/PlayfairDisplay-Regular.ttf"
        )),
        Cow::Borrowed(include_bytes!(
            "../../../design/fonts/PlayfairDisplay/PlayfairDisplay-SemiBold.ttf"
        )),
    ];
    cx.text_system()
        .add_fonts(fonts)
        .expect("failed to load Inter");
}

// ---------------------------------------------------------------------------------------
// Assets: Lucide catalog + our own icons (e.g. a filled star Lucide does not ship)
// ---------------------------------------------------------------------------------------

pub struct AppAssets;

const OWN_ICONS: &[(&str, &str)] = &[(
    "icons/app/star-filled.svg",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="currentColor" d="M11.48 3.5a.56.56 0 0 1 1.04 0l2.13 5.11a.56.56 0 0 0 .48.35l5.52.44c.5.04.7.66.32.99l-4.2 3.6a.56.56 0 0 0-.18.56l1.28 5.39a.56.56 0 0 1-.84.61l-4.73-2.89a.56.56 0 0 0-.59 0l-4.73 2.89a.56.56 0 0 1-.84-.61l1.28-5.39a.56.56 0 0 0-.18-.56l-4.2-3.6a.56.56 0 0 1 .32-.99l5.52-.44a.56.56 0 0 0 .48-.35z"/></svg>"#,
)];

pub const STAR_FILLED: &str = "icons/app/star-filled.svg";

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some((_, svg)) = OWN_ICONS.iter().find(|(p, _)| *p == path) {
            return Ok(Some(Cow::Borrowed(svg.as_bytes())));
        }
        gpui_kit::assets::AllAssets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        gpui_kit::assets::AllAssets.list(path)
    }
}

// ---------------------------------------------------------------------------------------
// Color
// ---------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appearance {
    Light,
    Dark,
}

/// Color tokens resolved to GPUI colors for one appearance. Mirrors every token, so
/// some fields may be unused by the current screens.
#[allow(dead_code)]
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
    pub accent_solid: Hsla,
    pub on_accent: Hsla,
    pub success: Hsla,
    pub on_success: Hsla,
    pub danger: Hsla,
    pub star: Hsla,
    pub glow: Hsla,
    pub backdrop_peak: Hsla,
    pub raised_fill: Hsla,
    pub stroke_top: Hsla,
    pub stroke_bottom: Hsla,
    pub hairline: Hsla,
    pub glow_alpha: f32,
}

fn hex(v: u32) -> Hsla {
    rgb(v).into()
}

impl Palette {
    fn from_tokens(t: &ColorTokens, glow_alpha: f32) -> Self {
        Self {
            background: hex(t.background),
            sidebar: hex(t.sidebar),
            surface: hex(t.surface),
            surface_hover: hex(t.surface_hover),
            border: hex(t.border),
            border_strong: hex(t.border_strong),
            text_primary: hex(t.text_primary),
            text_secondary: hex(t.text_secondary),
            text_tertiary: hex(t.text_tertiary),
            accent: hex(t.accent),
            accent_hover: hex(t.accent_hover),
            accent_soft: hex(t.accent_soft),
            accent_solid: hex(t.accent_solid),
            on_accent: hex(t.on_accent),
            success: hex(t.success),
            on_success: hex(t.on_success),
            danger: hex(t.danger),
            star: hex(t.star),
            glow: hex(t.glow),
            backdrop_peak: hex(t.backdrop_peak),
            raised_fill: hex(t.raised_fill),
            stroke_top: hex(t.stroke_top),
            stroke_bottom: hex(t.stroke_bottom),
            hairline: hex(t.hairline),
            glow_alpha,
        }
    }

    pub fn for_appearance(appearance: Appearance) -> Self {
        match appearance {
            Appearance::Light => Self::from_tokens(&tokens::LIGHT, surface::GLOW_ALPHA_LIGHT),
            Appearance::Dark => Self::from_tokens(&tokens::DARK, surface::GLOW_ALPHA_DARK),
        }
    }
}

/// Linear interpolation between two colors (for animated color changes).
pub fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let a = a.to_rgb();
    let b = b.to_rgb();
    let l = |x: f32, y: f32| x + (y - x) * t;
    Rgba {
        r: l(a.r, b.r),
        g: l(a.g, b.g),
        b: l(a.b, b.b),
        a: l(a.a, b.a),
    }
    .into()
}

// ---------------------------------------------------------------------------------------
// Surfaces — measured from the reference, not invented (tokens.json `surface`):
//   raised = flat fill + ONE 1pt stroke, lighter at the top, darker at the bottom
//   ghost  = transparent + uniform 1pt hairline (chips, icon buttons, disabled primary)
//   NO drop shadows, NO inner shadows, NO glow, NO gradient fills.
// ---------------------------------------------------------------------------------------

/// The stroke of a raised surface. GPUI borders are single-colour, so the gradient
/// stroke is a 1px-padded gradient frame around the fill: the same pixels as a stroke.
/// `focus` replaces the gradient with a solid colour of the same width.
/// Put the content in a child styled with [`Surface::raised_fill`].
pub fn frame(p: &Palette, radius: Pixels, focus: Option<Hsla>) -> Div {
    let stroke: Background = match focus {
        Some(color) => color.into(),
        None => linear_gradient(
            180.,
            linear_color_stop(p.stroke_top, 0.),
            linear_color_stop(p.stroke_bottom, 1.),
        ),
    };
    div()
        .rounded(radius)
        .p(px(surface::STROKE_WIDTH))
        .bg(stroke)
}

pub trait Surface: Styled + Sized {
    /// Flat fill inside a [`frame`] with outer radius `radius`.
    fn raised_fill(self, p: &Palette, radius: Pixels) -> Self {
        self.bg(p.raised_fill)
            .rounded(radius - px(surface::STROKE_WIDTH))
    }

    /// Transparent control with a uniform 1pt hairline.
    fn ghost(self, p: &Palette) -> Self {
        self.border_1().border_color(p.hairline)
    }

    /// 1pt hairline on the trailing edge (e.g. sidebar | content).
    fn hairline_right(self, p: &Palette) -> Self {
        self.border_r_1().border_color(p.hairline)
    }

    /// Primary action: flat accent fill.
    fn primary(self, p: &Palette) -> Self {
        self.bg(p.accent_solid).text_color(p.on_accent)
    }

    /// Disabled primary: becomes a ghost with a muted label (same shape, no fill).
    fn primary_disabled(self, p: &Palette) -> Self {
        self.ghost(p).text_color(p.text_tertiary)
    }
}

impl<T: Styled> Surface for T {}

/// 1pt hairline divider, inset to the text column (never edge to edge in a surface).
pub fn hairline_divider(p: &Palette, inset: Pixels) -> Div {
    div()
        .w_full()
        .pl(inset)
        .flex_shrink_0()
        .child(div().h(px(surface::STROKE_WIDTH)).bg(p.hairline))
}

/// Ambient light behind the content (the reference has soft light in the page
/// background). A background treatment only — surfaces themselves stay flat.
pub fn backdrop(p: &Palette) -> impl IntoElement {
    div().absolute().inset_0().bg(linear_gradient(
        180.,
        linear_color_stop(p.glow.opacity(p.glow_alpha), 0.),
        linear_color_stop(p.background.opacity(0.), 0.5),
    ))
}

// ---------------------------------------------------------------------------------------
// Radius & type
// ---------------------------------------------------------------------------------------

pub mod radius {
    use gpui_kit::{Pixels, px};

    use crate::tokens::radius as t;

    pub const SM: Pixels = px(t::SM);
    pub const MD: Pixels = px(t::MD);
    pub const LG: Pixels = px(t::LG);
}

/// Type scale (`type` in tokens.json): size / line height / weight.
pub trait TypeScale: Styled + Sized {
    fn type_style(self, size: f32, line: f32, weight: FontWeight) -> Self {
        self.text_size(px(size))
            .line_height(px(line))
            .font_weight(weight)
    }
    /// Editorial serif title (Playfair Display). Larger and lighter than a sans title.
    fn t_display(self) -> Self {
        self.font_family(FONT_DISPLAY)
            .type_style(34., 40., FontWeight::NORMAL)
    }
    fn t_brand(self) -> Self {
        self.font_family(FONT_DISPLAY)
            .type_style(21., 26., FontWeight::SEMIBOLD)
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

// ---------------------------------------------------------------------------------------
// Motion (`motion` in tokens.json)
// ---------------------------------------------------------------------------------------

pub mod motion {
    use super::*;
    use crate::tokens::motion as t;

    /// Reduced motion: `APP_REDUCE_MOTION=1`. GPUI exposes no OS accessibility setting,
    /// so this is an app/user preference. When on, transforms are dropped and every
    /// animation becomes a 100ms fade.
    pub fn reduced() -> bool {
        static REDUCED: OnceLock<bool> = OnceLock::new();
        *REDUCED.get_or_init(|| {
            std::env::var("APP_REDUCE_MOTION").is_ok_and(|v| v != "0" && !v.is_empty())
        })
    }

    #[derive(Clone, Copy)]
    pub enum Speed {
        Fast,
        Base,
        Slow,
    }

    #[derive(Clone, Copy)]
    pub enum Curve {
        Standard,
        Decelerate,
        /// Only for things leaving the screen *without* a layout change (e.g. an
        /// overlay sliding out). Never for collapsing rows: it waits, then pops.
        #[allow(dead_code)]
        Accelerate,
        /// Slight overshoot, for "pop" feedback (checkbox, star).
        Spring,
    }

    pub fn duration(speed: Speed) -> Duration {
        if reduced() {
            return Duration::from_millis(100);
        }
        Duration::from_millis(match speed {
            Speed::Fast => t::FAST_MS,
            Speed::Base => t::BASE_MS,
            Speed::Slow => t::SLOW_MS,
        })
    }

    /// A GPUI animation built from tokens.
    pub fn animation(speed: Speed, curve: Curve) -> Animation {
        let anim = Animation::new(duration(speed));
        if reduced() {
            return anim.with_easing(|t| t);
        }
        match curve {
            Curve::Standard => anim.with_easing(cubic_bezier(t::EASE_STANDARD)),
            Curve::Decelerate => anim.with_easing(cubic_bezier(t::EASE_DECELERATE)),
            Curve::Accelerate => anim.with_easing(cubic_bezier(t::EASE_ACCELERATE)),
            Curve::Spring => anim.with_easing(back_out),
        }
    }

    /// Transform amount scaled to 0 when motion is reduced (keep only the fade).
    pub fn travel(px_amount: f32, progress: f32) -> f32 {
        if reduced() {
            0.
        } else {
            px_amount * (1. - progress)
        }
    }

    /// Scale factor from `from` to 1.0, or 1.0 when motion is reduced.
    pub fn scale(from: f32, progress: f32) -> f32 {
        if reduced() {
            1.
        } else {
            from + (1. - from) * progress
        }
    }

    /// Ease-out with ~10% overshoot.
    fn back_out(t: f32) -> f32 {
        const C1: f32 = 1.70158;
        const C3: f32 = C1 + 1.;
        1. + C3 * (t - 1.).powi(3) + C1 * (t - 1.).powi(2)
    }

    /// CSS-style cubic-bezier(x1, y1, x2, y2) easing.
    pub fn cubic_bezier([x1, y1, x2, y2]: [f32; 4]) -> impl Fn(f32) -> f32 {
        move |x: f32| {
            if x <= 0. || x >= 1. {
                return x.clamp(0., 1.);
            }
            let bez = |t: f32, a: f32, b: f32| {
                let u = 1. - t;
                3. * u * u * t * a + 3. * u * t * t * b + t * t * t
            };
            let dbez = |t: f32, a: f32, b: f32| {
                let u = 1. - t;
                3. * u * u * a + 6. * u * t * (b - a) + 3. * t * t * (1. - b)
            };
            // Newton-Raphson for t such that x(t) = x, with bisection fallback.
            let mut t = x;
            for _ in 0..8 {
                let err = bez(t, x1, x2) - x;
                if err.abs() < 1e-4 {
                    break;
                }
                let d = dbez(t, x1, x2);
                if d.abs() < 1e-6 {
                    break;
                }
                t = (t - err / d).clamp(0., 1.);
            }
            bez(t, y1, y2)
        }
    }

    #[cfg(test)]
    mod tests {
        // Not `use super::*`: that would import GPUI's `test` macro (via `gpui_kit::*`)
        // and shadow the built-in `#[test]`.
        use super::{back_out, cubic_bezier, t};

        #[test]
        fn easing_endpoints_and_monotonic() {
            for curve in [t::EASE_STANDARD, t::EASE_DECELERATE, t::EASE_ACCELERATE] {
                let f = cubic_bezier(curve);
                assert!(f(0.).abs() < 1e-3 && (f(1.) - 1.).abs() < 1e-3);
                let mut prev = 0.;
                for i in 1..=20 {
                    let v = f(i as f32 / 20.);
                    assert!(v + 1e-3 >= prev, "not monotonic");
                    prev = v;
                }
            }
            assert!(back_out(0.7) > 1.0, "spring should overshoot");
            assert!((back_out(1.0) - 1.0).abs() < 1e-5);
        }
    }
}
