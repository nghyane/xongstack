use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{prelude::FluentBuilder as _, *};

use super::{Glyph, Label, OnClick, Tone};
use crate::IconName;
use crate::theme::{
    Palette, Surface as _, eid, frame, layout,
    motion::{self, Curve, Speed},
    size,
};
use crate::tokens::surface::STROKE_WIDTH;

/// Progress with a label: hairline track, cream fill. `tween(from, generation)` animates
/// from the previous value once per generation (never under reduced motion).
#[derive(IntoElement)]
pub struct Progress {
    label: SharedString,
    value: f32,
    tween: Option<(f32, u64)>,
    full_width: bool,
}

impl Progress {
    pub fn new(label: impl Into<SharedString>, value: f32) -> Self {
        Self {
            label: label.into(),
            value: value.clamp(0., 1.),
            tween: None,
            full_width: false,
        }
    }
    pub fn tween(mut self, from: f32, generation: u64) -> Self {
        if generation > 0 {
            self.tween = Some((from.clamp(0., 1.), generation));
        }
        self
    }
    pub fn full_width(mut self, on: bool) -> Self {
        self.full_width = on;
        self
    }
}

impl RenderOnce for Progress {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = Palette::get();
        let to = self.value;
        let fill = div().h_full().rounded_full().bg(p.text_primary);
        let fill = match self.tween {
            Some((from, g)) if !motion::reduced() => fill
                .with_animation(
                    eid("progress", g, 0),
                    motion::animation(Speed::Slow, Curve::Standard),
                    move |el, d| el.w(relative(from + (to - from) * d)),
                )
                .into_any_element(),
            _ => fill.w(relative(to)).into_any_element(),
        };
        v_flex()
            .map(|el| {
                if self.full_width {
                    el.w_full()
                } else {
                    el.w(px(layout::ASIDE))
                }
            })
            .gap(px(layout::STACK))
            .child(
                h_flex()
                    .justify_between()
                    .child(Label::caption(self.label))
                    .child(Label::caption(format!("{:.0}%", to * 100.)).tone(Tone::Primary)),
            )
            .child(
                div()
                    .h(px(4.))
                    .w_full()
                    .rounded_full()
                    .bg(p.hairline)
                    .child(fill),
            )
    }
}

/// Bottom toast: capsule surface, message, optional action ("Hoàn tác") with a key hint.
/// Animates in once per `id`.
#[derive(IntoElement)]
pub struct Toast {
    id: u64,
    message: SharedString,
    action: Option<(SharedString, SharedString, OnClick)>,
}

impl Toast {
    pub fn new(id: u64, message: impl Into<SharedString>) -> Self {
        Self {
            id,
            message: message.into(),
            action: None,
        }
    }
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        hint: impl Into<SharedString>,
        f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), hint.into(), Box::new(f)));
        self
    }
}

impl RenderOnce for Toast {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = Palette::get();
        let r = px(size::INPUT / 2.);
        let inner = size::INPUT - 2. * STROKE_WIDTH;
        frame(&p, r, None)
            .relative()
            .child(
                // Capsule like the composer: same height, text at the surface inset,
                // the action concentric (same inset on every side).
                h_flex()
                    .h(px(inner))
                    .gap(px(layout::INSET))
                    .pl(px(layout::INSET))
                    .pr(px((inner - layout::CONTROL) / 2.))
                    .raised_fill(&p, r)
                    .child(Label::secondary(self.message).tone(Tone::Primary))
                    .when_some(self.action, |el, (label, hint, f)| {
                        el.child(
                            h_flex()
                                .id(eid("toast-action", self.id, 0))
                                .h(px(layout::CONTROL))
                                .gap(px(layout::STACK))
                                .px(px(layout::GAP))
                                .rounded_full()
                                .cursor_pointer()
                                .hover(move |s| s.bg(p.hover))
                                .child(Glyph::new(IconName::Undo2).size(14.))
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(Label::secondary(label).tone(Tone::Primary)),
                                )
                                .child(Label::caption(hint).tone(Tone::Tertiary))
                                .on_click(f),
                        )
                    }),
            )
            .with_animation(
                eid("toast", self.id, 0),
                motion::animation(Speed::Base, Curve::Decelerate),
                |el, d| el.opacity(d).top(px(motion::travel(12., d))),
            )
    }
}

/// Empty list: feature icon (accent) in a ghost circle, title, hint.
#[derive(IntoElement)]
pub struct EmptyState {
    icon: IconName,
    title: SharedString,
    body: SharedString,
    key: u64,
}

impl EmptyState {
    pub fn new(
        icon: IconName,
        title: impl Into<SharedString>,
        body: impl Into<SharedString>,
    ) -> Self {
        Self {
            icon,
            title: title.into(),
            body: body.into(),
            key: 0,
        }
    }
    /// Replays the entrance animation when the key changes (e.g. filter switch).
    pub fn key(mut self, key: u64) -> Self {
        self.key = key;
        self
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = Palette::get();
        v_flex()
            .items_center()
            .py(px(layout::SECTION * 2.))
            .gap(px(layout::GAP))
            .child(
                div()
                    .size(px(size::ICON_BUTTON))
                    .rounded_full()
                    .ghost(&p)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(Glyph::new(self.icon).tone(Tone::Accent).size(20.)),
            )
            .child(Label::title(self.title))
            .child(Label::secondary(self.body))
            .with_animation(
                eid("empty", self.key, 0),
                motion::animation(Speed::Slow, Curve::Decelerate),
                |el, d| el.opacity(d).top(px(motion::travel(6., d))),
            )
    }
}
