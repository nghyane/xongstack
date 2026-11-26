//! Design system for the desktop app.
//!
//! Values come from `tokens.rs`, generated from `design/tokens.json` by
//! `scripts/gen-tokens.py`. Never hard-code a color, duration or radius in a screen.

use std::{borrow::Cow, sync::OnceLock, time::Duration};

use gpui_kit::component::h_flex;
use gpui_kit::*;

use crate::tokens::{self, ColorTokens, ElevationTokens, ShadowToken};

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
    pub accent_inverse: Hsla,
    pub on_accent: Hsla,
    pub success: Hsla,
    pub on_success: Hsla,
    pub danger: Hsla,
    pub star: Hsla,
    pub elev_top: Hsla,
    pub elev_bottom: Hsla,
    pub accent_top: Hsla,
    pub accent_bottom: Hsla,
    pub glow: Hsla,
    pub shadow: Hsla,
    pub recessed: Hsla,
    pub elevation: &'static ElevationTokens,
}

fn hex(v: u32) -> Hsla {
    rgb(v).into()
}

impl From<&ColorTokens> for Palette {
    fn from(t: &ColorTokens) -> Self {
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
            accent_inverse: hex(t.accent_inverse),
            on_accent: hex(t.on_accent),
            success: hex(t.success),
            on_success: hex(t.on_success),
            danger: hex(t.danger),
            star: hex(t.star),
            elev_top: hex(t.elev_top),
            elev_bottom: hex(t.elev_bottom),
            accent_top: hex(t.accent_top),
            accent_bottom: hex(t.accent_bottom),
            glow: hex(t.glow),
            shadow: hex(t.shadow),
            recessed: hex(t.recessed),
            elevation: &tokens::ELEVATION_LIGHT, // replaced per appearance below
        }
    }
}

impl Palette {
    pub fn for_appearance(appearance: Appearance) -> Self {
        match appearance {
            Appearance::Light => Palette {
                elevation: &tokens::ELEVATION_LIGHT,
                ..(&tokens::LIGHT).into()
            },
            Appearance::Dark => Palette {
                elevation: &tokens::ELEVATION_DARK,
                ..(&tokens::DARK).into()
            },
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
// Depth ("tactile" surfaces): gradient fill + rim highlight + hairline + layered shadow
// ---------------------------------------------------------------------------------------

fn shadows(layers: &[ShadowToken]) -> Vec<BoxShadow> {
    layers
        .iter()
        .map(|l| BoxShadow {
            color: hex(l.color).opacity(l.alpha),
            offset: point(px(l.x), px(l.y)),
            blur_radius: px(l.blur),
            spread_radius: px(l.spread),
            inset: l.inset,
        })
        .collect()
}

/// Raised shadow plus a 3px focus/error ring. Focus never recolors the outline:
/// the ring is the only signal (consistent across inputs, lists and buttons).
pub fn raised_with_ring(p: &Palette, ring: Hsla) -> Vec<BoxShadow> {
    let [x, y, blur, spread] = p.elevation.focus_glow;
    let mut layers = shadows(p.elevation.raised);
    // A soft glow, not a crisp ring: a sharp 3px ring reads as a recolored border.
    layers.push(BoxShadow {
        color: ring.opacity(p.elevation.focus_ring_alpha),
        offset: point(px(x), px(y)),
        blur_radius: px(blur),
        spread_radius: px(spread),
        inset: false,
    });
    layers
}

/// Depth styles. Use `raised` for cards, inputs and chips; `floating` only for things
/// that sit *above* content (toast, popovers); `accent_raised` for the primary button.
/// Do not stack depth on every element: flat rows inside a raised card stay flat.
pub trait Depth: Styled + Sized {
    fn raised(self, p: &Palette) -> Self {
        self.bg(linear_gradient(
            180.,
            linear_color_stop(p.elev_top, 0.),
            linear_color_stop(p.elev_bottom, 1.),
        ))
        // No outline: the edge is contact shadow + inner rim (top) + inner shade (bottom).
        .shadow(shadows(p.elevation.raised))
    }

    /// Recessed track: checkbox, progress track, segmented control background.
    fn well(self, p: &Palette) -> Self {
        self.shadow(shadows(p.elevation.well))
    }

    fn floating(self, p: &Palette) -> Self {
        self.shadow(shadows(p.elevation.floating))
    }

    /// Primary action: lit accent gradient, rim light and a soft colored glow.
    fn accent_raised(self, p: &Palette) -> Self {
        self.bg(linear_gradient(
            180.,
            linear_color_stop(p.accent_top, 0.),
            linear_color_stop(p.accent_bottom, 1.),
        ))
        .shadow(vec![
            // Same light model as `raised`: rim on top, shade at the bottom, no stroke.
            BoxShadow {
                color: white().opacity(0.28),
                offset: point(px(0.), px(1.)),
                blur_radius: px(0.),
                spread_radius: px(0.),
                inset: true,
            },
            BoxShadow {
                color: p.shadow.opacity(0.22),
                offset: point(px(0.), px(-1.)),
                blur_radius: px(0.),
                spread_radius: px(0.),
                inset: true,
            },
            BoxShadow {
                color: p.glow.opacity(0.35),
                offset: point(px(0.), px(4.)),
                blur_radius: px(14.),
                spread_radius: px(-4.),
                inset: false,
            },
        ])
    }

    /// Disabled control: pressed into the surface (well), no glow, muted label.
    /// Never "the enabled style at 45% opacity" — that reads as a washed-out blob.
    fn recessed(self, p: &Palette) -> Self {
        // Half-way between the surface and the page: pressed in, not a black hole.
        self.bg(p.recessed).well(p).text_color(p.text_tertiary)
    }
}

impl<T: Styled> Depth for T {}

/// Etched horizontal divider (dark line over light line). `inset` aligns it with the
/// text column; dividers never run edge to edge inside a raised surface.
pub fn etched_divider(p: &Palette, inset: Pixels) -> Div {
    let (dc, da) = p.elevation.divider_dark;
    let (lc, la) = p.elevation.divider_light;
    div()
        .w_full()
        .pl(inset)
        .flex_shrink_0()
        .child(div().h(px(1.)).bg(hex(dc).opacity(da)))
        .child(div().h(px(1.)).bg(hex(lc).opacity(la)))
}

/// Etched vertical edge, e.g. between sidebar and content (light line on the inside).
pub fn etched_edge_vertical(p: &Palette) -> Div {
    let (dc, da) = p.elevation.divider_dark;
    let (lc, la) = p.elevation.divider_light;
    h_flex()
        .absolute()
        .top_0()
        .bottom_0()
        .right_0()
        .child(div().w(px(1.)).h_full().bg(hex(lc).opacity(la)))
        .child(div().w(px(1.)).h_full().bg(hex(dc).opacity(da)))
}

/// Ambient light behind the content: two large soft glows and a top sheen. Without it,
/// depth effects disappear on a flat background (see docs/LESSONS.md, F1).
pub fn backdrop(p: &Palette) -> impl IntoElement {
    let glow = |x: f32, y: f32, size: f32, alpha: f32| {
        div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .size(px(size))
            .rounded_full()
            .shadow(vec![BoxShadow {
                color: p.glow.opacity(alpha),
                offset: point(px(0.), px(0.)),
                blur_radius: px(size * 0.9),
                spread_radius: px(size * 0.25),
                inset: false,
            }])
    };
    let a = p.elevation.glow_alpha;
    div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .bg(linear_gradient(
            180.,
            linear_color_stop(p.glow.opacity(a * 0.45), 0.),
            linear_color_stop(p.background.opacity(0.), 0.45),
        ))
        .child(glow(-120., -160., 360., a))
        .child(glow(640., -220., 300., a * 0.7))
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
