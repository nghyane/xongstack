use gpui_kit::component::Icon as LucideIcon;
use gpui_kit::{prelude::FluentBuilder as _, *};

use crate::IconName;
use crate::theme::{
    Colors, STAR_FILLED, TextRole, Theme, TypeScale as _, eid,
    motion::{self, Curve, Speed},
};

/// Colour meaning for text and icons. The UI is monochrome: hue only carries meaning
/// (star, danger).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Primary,
    Secondary,
    /// Placeholder, shortcut hints — never information.
    Tertiary,
    /// Default for icons.
    Icon,
    Accent,
    OnAccent,
    Star,
    Danger,
}

impl Tone {
    pub(crate) fn color(self, c: &Colors) -> Hsla {
        match self {
            Self::Primary => c.text,
            Self::Secondary => c.text_secondary,
            Self::Tertiary => c.text_tertiary,
            Self::Icon => c.icon,
            Self::Accent => c.accent_text,
            Self::OnAccent => c.on_accent,
            Self::Star => c.star,
            Self::Danger => c.danger,
        }
    }
}

/// Text in a type role (tokens.json `type`).
#[derive(IntoElement)]
pub struct Label {
    role: TextRole,
    tone: Tone,
    content: SharedString,
    strike: bool,
    truncate: bool,
}

impl Label {
    fn new(role: TextRole, tone: Tone, content: impl Into<SharedString>) -> Self {
        Self {
            role,
            tone,
            content: content.into(),
            strike: false,
            truncate: false,
        }
    }
    /// List title.
    pub fn display(s: impl Into<SharedString>) -> Self {
        Self::new(TextRole::Display, Tone::Primary, s)
    }
    pub fn headline(s: impl Into<SharedString>) -> Self {
        Self::new(TextRole::Headline, Tone::Primary, s)
    }
    /// Task titles, input text.
    pub fn body(s: impl Into<SharedString>) -> Self {
        Self::new(TextRole::Body, Tone::Primary, s)
    }
    /// Secondary UI text: sidebar, subtitles, toasts.
    pub fn callout(s: impl Into<SharedString>) -> Self {
        Self::new(TextRole::Callout, Tone::Primary, s)
    }
    pub fn callout_strong(s: impl Into<SharedString>) -> Self {
        Self::new(TextRole::CalloutStrong, Tone::Primary, s)
    }
    pub fn caption(s: impl Into<SharedString>) -> Self {
        Self::new(TextRole::Caption, Tone::Secondary, s)
    }
    /// Group and section labels.
    pub fn caption_strong(s: impl Into<SharedString>) -> Self {
        Self::new(TextRole::CaptionStrong, Tone::Secondary, s)
    }
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    pub fn strike(mut self, on: bool) -> Self {
        self.strike = on;
        self
    }
    /// One line, ellipsis at the end.
    pub fn truncate(mut self) -> Self {
        self.truncate = true;
        self
    }
}

impl RenderOnce for Label {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::colors(cx);
        div()
            .text_role(self.role)
            .text_color(self.tone.color(&c))
            .when(self.strike, |el| el.line_through())
            .when(self.truncate, |el| el.min_w_0().truncate())
            .child(self.content)
    }
}

/// A Lucide icon (or the design system's filled star) in a tone.
#[derive(IntoElement)]
pub struct Icon {
    name: Option<IconName>,
    tone: Tone,
    size: f32,
    pop: Option<(u64, u64)>,
}

impl Icon {
    pub fn new(name: IconName) -> Self {
        Self {
            name: Some(name),
            tone: Tone::Icon,
            size: crate::theme::layout::ICON,
            pop: None,
        }
    }
    /// Filled star ("quan trọng"): shape + colour, never colour alone.
    pub fn star_filled() -> Self {
        Self {
            name: None,
            tone: Tone::Star,
            size: crate::theme::layout::ICON,
            pop: None,
        }
    }
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// Smaller glyph (chevrons, inline hints).
    pub fn small(mut self) -> Self {
        self.size = crate::theme::layout::ICON_SM;
        self
    }
    /// Spring "pop" from half size once per `generation`; `key` identifies the owner.
    pub fn pop(mut self, key: u64, generation: Option<u64>) -> Self {
        self.pop = generation.map(|g| (key, g));
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::colors(cx);
        let icon = match self.name {
            Some(name) => LucideIcon::new(name),
            None => LucideIcon::default().path(STAR_FILLED),
        };
        let size = self.size;
        let icon = icon.size(px(size)).text_color(self.tone.color(&c));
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
