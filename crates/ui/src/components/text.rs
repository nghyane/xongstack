use gpui_kit::component::Icon;
use gpui_kit::{prelude::FluentBuilder as _, *};

use crate::IconName;
use crate::theme::{
    FONT_DISPLAY, Palette, STAR_FILLED, TypeScale as _, eid,
    motion::{self, Curve, Speed},
    tracked,
};

/// Colour role of text and icons (tokens.json `roles`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Titles, item text.
    Primary,
    /// Every informative secondary text.
    Secondary,
    /// Placeholder, disabled, decorative — never information.
    Tertiary,
    /// Icons of controls, chip text.
    Control,
    /// Brand word, feature icons, starred, errors. Never buttons or focus.
    Accent,
}

impl Tone {
    pub(crate) fn color(self, p: &Palette) -> Hsla {
        match self {
            Tone::Primary => p.text_primary,
            Tone::Secondary => p.text_secondary,
            Tone::Tertiary => p.text_tertiary,
            Tone::Control => p.control,
            Tone::Accent => p.accent,
        }
    }
}

#[derive(Clone, Copy)]
enum Role {
    Display,
    Brand,
    Title,
    Body,
    Secondary,
    Caption,
    Overline,
}

/// Text in one of the type roles (tokens.json `type`).
#[derive(IntoElement)]
pub struct Label {
    role: Role,
    tone: Tone,
    content: SharedString,
    strike: bool,
    truncate: bool,
}

impl Label {
    fn new(role: Role, tone: Tone, content: impl Into<SharedString>) -> Self {
        Self {
            role,
            tone,
            content: content.into(),
            strike: false,
            truncate: false,
        }
    }
    /// Serif page title.
    pub fn display(s: impl Into<SharedString>) -> Self {
        Self::new(Role::Display, Tone::Primary, s)
    }
    /// Serif brand wordmark size.
    pub fn brand(s: impl Into<SharedString>) -> Self {
        Self::new(Role::Brand, Tone::Primary, s)
    }
    pub fn title(s: impl Into<SharedString>) -> Self {
        Self::new(Role::Title, Tone::Primary, s)
    }
    pub fn body(s: impl Into<SharedString>) -> Self {
        Self::new(Role::Body, Tone::Primary, s)
    }
    pub fn secondary(s: impl Into<SharedString>) -> Self {
        Self::new(Role::Secondary, Tone::Secondary, s)
    }
    pub fn caption(s: impl Into<SharedString>) -> Self {
        Self::new(Role::Caption, Tone::Secondary, s)
    }
    /// Uppercase, widely spaced label (the reference tagline style).
    pub fn overline(s: impl Into<SharedString>) -> Self {
        Self::new(Role::Overline, Tone::Secondary, s)
    }
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    pub fn strike(mut self, on: bool) -> Self {
        self.strike = on;
        self
    }
    pub fn truncate(mut self) -> Self {
        self.truncate = true;
        self
    }
}

impl RenderOnce for Label {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = Palette::get();
        let el = div().text_color(self.tone.color(&p));
        let el = match self.role {
            Role::Display => el.t_display(),
            Role::Brand => el.t_brand(),
            Role::Title => el.t_title(),
            Role::Body => el.t_body(),
            Role::Secondary => el.t_secondary(),
            Role::Caption => el.t_caption(),
            Role::Overline => el.t_overline(),
        };
        let content: SharedString = match self.role {
            Role::Overline => tracked(&self.content).into(),
            _ => self.content,
        };
        el.when(self.strike, |el| el.line_through())
            .when(self.truncate, |el| el.min_w_0().truncate())
            .when(matches!(self.role, Role::Display | Role::Brand), |el| {
                el.font_family(FONT_DISPLAY)
            })
            .child(content)
    }
}

/// An icon in a tone. `Glyph::star_filled()` is the design system's own filled star.
#[derive(IntoElement)]
pub struct Glyph {
    name: Option<IconName>,
    tone: Tone,
    size: f32,
    pop: Option<(u64, u64)>,
}

impl Glyph {
    pub fn new(name: IconName) -> Self {
        Self {
            name: Some(name),
            tone: Tone::Control,
            size: 16.,
            pop: None,
        }
    }
    pub fn star_filled() -> Self {
        Self {
            name: None,
            tone: Tone::Accent,
            size: 16.,
            pop: None,
        }
    }
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
    /// Spring "pop" from half size, once per `generation` (e.g. just starred).
    /// `key` identifies the owner (row id) so two glyphs never share an animation.
    pub fn pop(mut self, key: u64, generation: Option<u64>) -> Self {
        self.pop = generation.map(|g| (key, g));
        self
    }
}

impl RenderOnce for Glyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = Palette::get();
        let icon = match self.name {
            Some(name) => Icon::new(name),
            None => Icon::default().path(STAR_FILLED),
        };
        let size = self.size;
        let icon = icon.size(px(size)).text_color(self.tone.color(&p));
        match self.pop {
            Some((key, g)) => icon
                .with_animation(
                    eid("pop", key, g),
                    motion::animation(Speed::Base, Curve::Spring),
                    move |i, d| i.size(px(size * motion::scale(0.5, d))),
                )
                .into_any_element(),
            None => icon.into_any_element(),
        }
    }
}
