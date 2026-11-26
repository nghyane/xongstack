//! Design system for the desktop app.
//!
//! Values come from `tokens.rs`, generated from `design/tokens.json` by
//! `scripts/gen-tokens.py`. Never hard-code a color, duration or radius in a screen.

use std::{borrow::Cow, sync::OnceLock, time::Duration};

use gpui_kit::component::h_flex;
use gpui_kit::*;

use crate::tokens::{self, ColorTokens, surface, typescale};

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

/// Keeps gpui-component widgets (Input, Tooltip) in our palette.
pub fn sync_component_theme(cx: &mut App) {
    use gpui_kit::component::{Theme, ThemeMode};
    Theme::change(ThemeMode::Dark, None, cx);
    let p = Palette::get();
    let theme = Theme::global_mut(cx);
    theme.font_family = FONT_FAMILY.into();
    theme.font_size = px(typescale::BODY.0);
    theme.foreground = p.text_primary;
    theme.muted_foreground = p.text_tertiary; // placeholder
    theme.caret = p.text_primary;
    theme.selection = p.control.opacity(0.35);
    theme.background = p.raised_fill;
    theme.popover = p.raised_fill;
    theme.popover_foreground = p.text_primary;
    theme.border = p.hairline;
}

// ---------------------------------------------------------------------------------------
// Color — one dark palette, measured from the reference (tokens.json `color` + `roles`)
// ---------------------------------------------------------------------------------------

#[derive(Clone, Copy)]
pub struct Palette {
    pub background: Hsla,
    pub raised_fill: Hsla,
    pub stroke_top: Hsla,
    pub stroke_bottom: Hsla,
    pub hairline: Hsla,
    pub hover: Hsla,
    pub backdrop_sheen: Hsla,
    /// Titles, item text, primary button fill (cream).
    pub text_primary: Hsla,
    /// Every informative secondary text (subtitles, counts, dates, done items).
    pub text_secondary: Hsla,
    /// Placeholder, disabled, decorative only — never information.
    pub text_tertiary: Hsla,
    /// Ghost chip text, icon buttons, checkbox ring.
    pub control: Hsla,
    /// Brand word, feature icons, starred, error text. Never buttons/focus/selection.
    pub accent: Hsla,
    pub on_primary: Hsla,
}

fn hex(v: u32) -> Hsla {
    rgb(v).into()
}

impl Palette {
    pub fn get() -> Self {
        let t: &ColorTokens = &tokens::COLORS;
        Self {
            background: hex(t.background),
            raised_fill: hex(t.raised_fill),
            stroke_top: hex(t.stroke_top),
            stroke_bottom: hex(t.stroke_bottom),
            hairline: hex(t.hairline),
            hover: hex(t.hover),
            backdrop_sheen: hex(t.backdrop_sheen),
            text_primary: hex(t.text_primary),
            text_secondary: hex(t.text_secondary),
            text_tertiary: hex(t.text_tertiary),
            control: hex(t.control),
            accent: hex(t.accent),
            on_primary: hex(t.on_primary),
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
// Surfaces — measured (tokens.json `surface`):
//   raised = flat fill + ONE 1pt stroke, strokeTop at the top → strokeBottom at the bottom
//   ghost  = transparent + uniform 1pt hairline
//   tag    = raised fill, no stroke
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

    /// Primary action: cream fill, black label.
    fn primary(self, p: &Palette) -> Self {
        self.bg(p.text_primary).text_color(p.on_primary)
    }

    /// Ghost on top of a raised surface. The measured hairline (#1F1F21) is for the
    /// black page and disappears on #1C1C1E, so on a surface the ring uses strokeTop.
    fn ghost_on_surface(self, p: &Palette) -> Self {
        self.border_1().border_color(p.stroke_top)
    }

    /// Disabled primary (it sits on the input surface): ghost ring + tertiary label.
    fn primary_disabled(self, p: &Palette) -> Self {
        self.ghost_on_surface(p).text_color(p.text_tertiary)
    }
}

impl<T: Styled> Surface for T {}

/// 1pt divider *inside* a raised surface, inset to the text column. Uses strokeBottom
/// (the surface's own darker edge tone): the page hairline is invisible on the fill.
pub fn hairline_divider(p: &Palette, inset: Pixels) -> Div {
    div()
        .w_full()
        .pl(inset)
        .flex_shrink_0()
        .child(div().h(px(surface::STROKE_WIDTH)).bg(p.stroke_bottom))
}

/// The reference page is black with a faint neutral sheen at the top. Background only.
pub fn backdrop(p: &Palette) -> impl IntoElement {
    div().absolute().inset_0().bg(linear_gradient(
        180.,
        linear_color_stop(p.backdrop_sheen, 0.),
        linear_color_stop(p.background, 0.4),
    ))
}

// ---------------------------------------------------------------------------------------
// Radius, size & type (tokens.json `radius`, `size`, `type`)
// ---------------------------------------------------------------------------------------

pub mod radius {
    use gpui_kit::{Pixels, px};

    use crate::tokens::radius as t;

    pub const CHIP: Pixels = px(t::CHIP);
    pub const CARD: Pixels = px(t::CARD);
}

pub mod size {
    pub use crate::tokens::size::*;
}

/// Keylines (tokens.json `layout`). Measured from a surface's fill edge.
pub mod layout {
    pub use crate::tokens::layout::*;

    /// Where text starts inside any surface (rows, composer, section header, footer).
    pub const TEXT: f32 = INSET + LEADING + GAP;
}

/// One line of content inside a surface — the only place the keylines are applied:
/// `[INSET][LEADING column, glyph centred][GAP][content…][trailing][TRAILING_INSET]`.
/// The leading column is always reserved, so text lands on `layout::TEXT` with or
/// without an icon. `in_highlight`: the line sits in a highlight chip that is already
/// `HIGHLIGHT_INSET` from the surface edge.
pub fn line(height: f32, leading: Option<AnyElement>, in_highlight: bool) -> Div {
    let shift = if in_highlight {
        layout::HIGHLIGHT_INSET
    } else {
        0.
    };
    h_flex()
        .h(px(height))
        .flex_shrink_0()
        .pl(px(layout::INSET - shift))
        .pr(px(layout::TRAILING_INSET - shift))
        .gap(px(layout::GAP))
        .child(
            div()
                .w(px(layout::LEADING))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .children(leading),
        )
}

pub trait TypeScale: Styled + Sized {
    fn type_style(self, (size, line, weight): (f32, f32, u16)) -> Self {
        self.text_size(px(size))
            .line_height(px(line))
            .font_weight(FontWeight(weight as f32))
    }
    /// Editorial serif page title (Playfair Display).
    fn t_display(self) -> Self {
        self.font_family(FONT_DISPLAY)
            .type_style(typescale::DISPLAY)
    }
    fn t_brand(self) -> Self {
        self.font_family(FONT_DISPLAY).type_style(typescale::BRAND)
    }
    fn t_title(self) -> Self {
        self.type_style(typescale::TITLE)
    }
    fn t_body(self) -> Self {
        self.type_style(typescale::BODY)
    }
    fn t_secondary(self) -> Self {
        self.type_style(typescale::SECONDARY)
    }
    fn t_caption(self) -> Self {
        self.type_style(typescale::CAPTION)
    }
    /// Uppercase, widely spaced label (the reference tagline style).
    fn t_overline(self) -> Self {
        self.type_style(typescale::OVERLINE)
    }
}

impl<T: Styled> TypeScale for T {}

/// GPUI has no letter-spacing, so wide uppercase labels insert a hair space (U+200A)
/// between letters. iOS/Android use real tracking.
pub fn tracked(text: &str) -> String {
    let upper = text.to_uppercase();
    let mut out = String::with_capacity(upper.len() * 4);
    for (i, ch) in upper.chars().enumerate() {
        if i > 0 {
            out.push('\u{200A}');
        }
        out.push(ch);
        if ch == ' ' {
            out.push('\u{200A}');
        }
    }
    out
}

/// Stable element id from a name and two numbers (animations replay when it changes).
pub fn eid(prefix: &str, a: u64, b: u64) -> ElementId {
    SharedString::from(format!("{prefix}-{a}-{b}")).into()
}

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

    /// How long a just-completed row stays in place before it moves to its group
    /// (the user must see the checkbox animation first).
    pub fn settle() -> Duration {
        duration(Speed::Slow) * 2
    }

    /// When to commit a removal to the store: one frame after the exit animation,
    /// never before (a removed row no longer exists to animate).
    pub fn exit_commit() -> Duration {
        duration(Speed::Base) + Duration::from_millis(32)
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
