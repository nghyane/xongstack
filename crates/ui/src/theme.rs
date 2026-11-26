//! Theme: colour roles for the active appearance, text roles, keylines and the few
//! drawing primitives every component shares. Private to `app_ui`: screens never see a
//! colour, they pick a component and a variant.
//!
//! Values come from `tokens.rs`, generated from `design/tokens.json`.

use std::{borrow::Cow, sync::OnceLock, time::Duration};

use gpui_kit::component::h_flex;
use gpui_kit::*;

use crate::tokens::{self, ColorTokens, ShadowToken, ThemeTokens, typescale};

pub const FONT_FAMILY: &str = tokens::FONT_FAMILY;

/// Registers the bundled Be Vietnam Pro (SIL OFL, designed for Vietnamese).
pub fn load_fonts(cx: &mut App) {
    let fonts: Vec<Cow<'static, [u8]>> = vec![
        Cow::Borrowed(include_bytes!(
            "../../../design/fonts/BeVietnamPro/BeVietnamPro-Regular.ttf"
        )),
        Cow::Borrowed(include_bytes!(
            "../../../design/fonts/BeVietnamPro/BeVietnamPro-Medium.ttf"
        )),
        Cow::Borrowed(include_bytes!(
            "../../../design/fonts/BeVietnamPro/BeVietnamPro-SemiBold.ttf"
        )),
        Cow::Borrowed(include_bytes!(
            "../../../design/fonts/BeVietnamPro/BeVietnamPro-Bold.ttf"
        )),
    ];
    cx.text_system()
        .add_fonts(fonts)
        .expect("failed to load Be Vietnam Pro");
}

// ---------------------------------------------------------------------------------------
// Assets: Lucide catalog + our own icons (Lucide ships no filled star)
// ---------------------------------------------------------------------------------------

pub struct AppAssets;

pub const STAR_FILLED: &str = "icons/app/star-filled.svg";

const OWN_ICONS: &[(&str, &str)] = &[(
    STAR_FILLED,
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="currentColor" d="M11.48 3.5a.56.56 0 0 1 1.04 0l2.13 5.11a.56.56 0 0 0 .48.35l5.52.44c.5.04.7.66.32.99l-4.2 3.6a.56.56 0 0 0-.18.56l1.28 5.39a.56.56 0 0 1-.84.61l-4.73-2.89a.56.56 0 0 0-.59 0l-4.73 2.89a.56.56 0 0 1-.84-.61l1.28-5.39a.56.56 0 0 0-.18-.56l-4.2-3.6a.56.56 0 0 1 .32-.99l5.52-.44a.56.56 0 0 0 .48-.35z"/></svg>"#,
)];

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
// Theme
// ---------------------------------------------------------------------------------------

/// What the user chose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

/// What is on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appearance {
    Light,
    Dark,
}

fn hsla(c: u32) -> Hsla {
    rgba(c).into()
}

/// Colour roles (docs/DESIGN.md). Private to the crate.
#[derive(Clone, Copy)]
pub struct Colors {
    pub canvas: Hsla,
    pub surface: Hsla,
    pub raised: Hsla,
    pub hover: Hsla,
    pub canvas_hover: Hsla,
    pub selected: Hsla,
    pub border: Hsla,
    pub text: Hsla,
    pub text_secondary: Hsla,
    pub text_tertiary: Hsla,
    pub icon: Hsla,
    pub control: Hsla,
    pub accent: Hsla,
    pub accent_text: Hsla,
    pub on_accent: Hsla,
    pub focus_ring: Hsla,
    pub star: Hsla,
    pub danger: Hsla,
    pub scrim: Hsla,
    /// Identity colour (chanh): logo, celebration. A fill only, under `on_brand`.
    pub brand: Hsla,
    pub on_brand: Hsla,
    /// The moment of completion (checkbox, progress): branded and ≥ 3:1 in both themes.
    pub done: Hsla,
    pub on_done: Hsla,
}

impl From<&ColorTokens> for Colors {
    fn from(t: &ColorTokens) -> Self {
        Self {
            canvas: hsla(t.canvas),
            surface: hsla(t.surface),
            raised: hsla(t.raised),
            hover: hsla(t.hover),
            canvas_hover: hsla(t.canvas_hover),
            selected: hsla(t.selected),
            border: hsla(t.border),
            text: hsla(t.text),
            text_secondary: hsla(t.text_secondary),
            text_tertiary: hsla(t.text_tertiary),
            icon: hsla(t.icon),
            control: hsla(t.control),
            accent: hsla(t.accent),
            accent_text: hsla(t.accent_text),
            on_accent: hsla(t.on_accent),
            focus_ring: hsla(t.focus_ring),
            star: hsla(t.star),
            danger: hsla(t.danger),
            scrim: hsla(t.scrim),
            brand: hsla(t.brand),
            on_brand: hsla(t.on_brand),
            done: hsla(t.done),
            on_done: hsla(t.on_done),
        }
    }
}

pub struct Theme {
    pub mode: ThemeMode,
    pub appearance: Appearance,
    pub colors: Colors,
    overlay_shadow: &'static [ShadowToken],
    panel_shadow: &'static [ShadowToken],
}

impl Global for Theme {}

fn box_shadows(tokens: &[ShadowToken]) -> Vec<BoxShadow> {
    tokens
        .iter()
        .map(|s| BoxShadow {
            color: hsla(s.color),
            offset: point(px(s.x), px(s.y)),
            blur_radius: px(s.blur),
            spread_radius: px(s.spread),
            inset: false,
        })
        .collect()
}

impl Theme {
    fn build(mode: ThemeMode, appearance: Appearance) -> Self {
        let tokens: &ThemeTokens = match appearance {
            Appearance::Light => &tokens::LIGHT,
            Appearance::Dark => &tokens::DARK,
        };
        Self {
            mode,
            appearance,
            colors: Colors::from(&tokens.colors),
            overlay_shadow: tokens.overlay_shadow,
            panel_shadow: tokens.panel_shadow,
        }
    }

    pub fn of(cx: &App) -> &Theme {
        cx.global::<Theme>()
    }

    /// The colour roles of the active appearance (cheap copy).
    pub fn colors(cx: &App) -> Colors {
        cx.global::<Theme>().colors
    }

    /// Floating layers: the first layer is a 1px ring, the rest soft depth.
    pub fn overlay_shadow(&self) -> Vec<BoxShadow> {
        box_shadows(self.overlay_shadow)
    }

    /// Overlay depth with the ring recoloured (focus / error on a floating field).
    pub fn overlay_shadow_with_ring(&self, ring: Hsla) -> Vec<BoxShadow> {
        let mut shadows = self.overlay_shadow();
        if let Some(first) = shadows.first_mut() {
            first.color = ring;
        }
        shadows
    }

    /// The content panel: a hairline ring (and a touch of depth in light mode).
    pub fn panel_shadow(&self) -> Vec<BoxShadow> {
        box_shadows(self.panel_shadow)
    }
}

fn resolve(mode: ThemeMode, window: Option<&Window>) -> Appearance {
    match mode {
        ThemeMode::Light => Appearance::Light,
        ThemeMode::Dark => Appearance::Dark,
        ThemeMode::System => match window.map(|w| w.appearance()) {
            Some(WindowAppearance::Dark | WindowAppearance::VibrantDark) => Appearance::Dark,
            _ => Appearance::Light,
        },
    }
}

/// Installs the theme (call once at startup).
pub fn init_theme(mode: ThemeMode, cx: &mut App) {
    cx.set_global(Theme::build(mode, resolve(mode, None)));
    sync_component_theme(cx);
}

/// Changes the mode (e.g. from a command) and redraws.
pub fn set_mode(mode: ThemeMode, window: &mut Window, cx: &mut App) {
    cx.set_global(Theme::build(mode, resolve(mode, Some(window))));
    sync_component_theme(cx);
    window.refresh();
}

/// Re-resolves `System` against the window (on open and when the OS appearance changes).
pub fn sync_window(window: &mut Window, cx: &mut App) {
    let mode = Theme::of(cx).mode;
    let appearance = resolve(mode, Some(window));
    if appearance != Theme::of(cx).appearance {
        cx.set_global(Theme::build(mode, appearance));
    }
    sync_component_theme(cx);
    window.refresh();
}

/// gpui-component widgets (text input, tooltip, popup menu) read their own theme; keep it
/// in our roles.
fn sync_component_theme(cx: &mut App) {
    use gpui_kit::component::{Theme as ComponentTheme, ThemeMode as ComponentMode};
    let (appearance, c) = (Theme::of(cx).appearance, Theme::colors(cx));
    let shadow = !Theme::of(cx).overlay_shadow.is_empty();
    ComponentTheme::change(
        match appearance {
            Appearance::Light => ComponentMode::Light,
            Appearance::Dark => ComponentMode::Dark,
        },
        None,
        cx,
    );
    let t = ComponentTheme::global_mut(cx);
    t.font_family = FONT_FAMILY.into();
    t.font_size = px(typescale::CALLOUT.0);
    t.radius = px(tokens::radius::MD);
    t.radius_lg = px(tokens::radius::LG);
    t.shadow = shadow;
    t.foreground = c.text;
    t.muted_foreground = c.text_tertiary;
    t.caret = c.accent;
    t.selection = c.accent.opacity(0.28);
    t.background = c.surface;
    t.popover = c.raised;
    t.popover_foreground = c.text;
    t.border = c.border;
    t.input = c.border;
    t.ring = c.accent;
    t.accent = c.hover;
    t.accent_foreground = c.text;
}

// ---------------------------------------------------------------------------------------
// Text roles (tokens.json `type`)
// ---------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextRole {
    Display,
    Headline,
    Body,
    Callout,
    CalloutStrong,
    Caption,
    CaptionStrong,
}

impl TextRole {
    fn spec(self) -> (f32, f32, u16) {
        match self {
            Self::Display => typescale::DISPLAY,
            Self::Headline => typescale::HEADLINE,
            Self::Body => typescale::BODY,
            Self::Callout => typescale::CALLOUT,
            Self::CalloutStrong => typescale::CALLOUT_STRONG,
            Self::Caption => typescale::CAPTION,
            Self::CaptionStrong => typescale::CAPTION_STRONG,
        }
    }
}

pub trait TypeScale: Styled + Sized {
    fn text_role(self, role: TextRole) -> Self {
        let (size, line, weight) = role.spec();
        self.text_size(px(size))
            .line_height(px(line))
            .font_weight(FontWeight(weight as f32))
    }
}

impl<T: Styled> TypeScale for T {}

// ---------------------------------------------------------------------------------------
// Shape, keylines, primitives
// ---------------------------------------------------------------------------------------

pub mod radius {
    use gpui_kit::{Pixels, px};

    use crate::tokens::radius as t;

    pub const XS: Pixels = px(t::XS);
    pub const SM: Pixels = px(t::SM);
    pub const MD: Pixels = px(t::MD);
    pub const LG: Pixels = px(t::LG);
}

/// Keylines and sizes (tokens.json `layout`).
pub mod layout {
    pub use crate::tokens::layout::*;

    /// Where text starts in a line, from the column edge.
    pub const TEXT: f32 = ROW_PAD + LEADING + GAP;
}

/// One line of content — the only place the keylines are applied:
/// `[ROW_PAD][LEADING column, glyph centred][GAP][content…][ROW_PAD]`.
/// The leading column is always reserved, so text lands on `layout::TEXT`.
pub fn line(height: f32, leading: Option<AnyElement>) -> Div {
    h_flex()
        .h(px(height))
        .flex_shrink_0()
        .px(px(layout::ROW_PAD))
        .gap(px(layout::GAP))
        .child(
            div()
                .w(px(layout::LEADING))
                .h_full()
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .children(leading),
        )
}

/// A layer floating above content (toast, palette, menu, composer): raised fill, a 1px
/// ring and soft depth — all from the shadow, so no border shifts the content.
pub fn overlay_surface(theme: &Theme) -> Div {
    div()
        .bg(theme.colors.raised)
        .rounded(radius::LG)
        .shadow(theme.overlay_shadow())
}

/// Focus: accent border + a soft 3px ring outside. Error uses the danger colour.
pub fn focus_ring<E: Styled>(el: E, color: Hsla, ring: Hsla) -> E {
    el.border_color(color).shadow(vec![BoxShadow {
        color: ring,
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(3.),
        inset: false,
    }])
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

    /// Linear colour interpolation (for colour tweens).
    pub fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
        let (a, b) = (Rgba::from(a), Rgba::from(b));
        let l = |x: f32, y: f32| x + (y - x) * t;
        Rgba {
            r: l(a.r, b.r),
            g: l(a.g, b.g),
            b: l(a.b, b.b),
            a: l(a.a, b.a),
        }
        .into()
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
