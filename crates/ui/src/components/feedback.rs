use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{prelude::FluentBuilder as _, *};

use super::{BrandMark, Button, ButtonSize, ButtonVariant, Icon, Label, OnClick, Tone};
use crate::IconName;
use crate::theme::{
    Theme, eid, layout,
    motion::{self, Curve, Speed},
    overlay_surface,
};

/// Completion pie: a thin outline with the done share filled from 12 o'clock. A pie
/// reads as progress; a bare arc reads as "loading". `tween(from, generation)` animates
/// from the previous value once per generation (never under reduced motion).
#[derive(IntoElement)]
pub struct ProgressRing {
    value: f32,
    tween: Option<(f32, u64)>,
}

impl ProgressRing {
    pub fn new(value: f32) -> Self {
        Self {
            value: value.clamp(0., 1.),
            tween: None,
        }
    }
    pub fn tween(mut self, from: f32, generation: u64) -> Self {
        if generation > 0 {
            self.tween = Some((from.clamp(0., 1.), generation));
        }
        self
    }
}

fn pie_canvas(value: f32, outline: Hsla, fill: Hsla) -> impl IntoElement {
    use std::f32::consts::{FRAC_PI_2, PI, TAU};
    let size = layout::RING;
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let stroke = 1.5;
            let c = point(
                bounds.origin.x + px(size / 2.),
                bounds.origin.y + px(size / 2.),
            );
            let at =
                |r: f32, angle: f32| point(c.x + px(r * angle.cos()), c.y + px(r * angle.sin()));
            let top = -FRAC_PI_2;
            // Outline.
            let r = (size - stroke) / 2.;
            let mut ring = PathBuilder::stroke(px(stroke));
            ring.move_to(at(r, top));
            ring.arc_to(point(px(r), px(r)), px(0.), false, true, at(r, top + PI));
            ring.arc_to(point(px(r), px(r)), px(0.), false, true, at(r, top));
            if let Ok(p) = ring.build() {
                window.paint_path(p, outline);
            }
            // Filled wedge, inset from the outline.
            if value <= 0.001 {
                return;
            }
            let r = size / 2. - stroke - 1.5;
            let radii = point(px(r), px(r));
            let mut pie = PathBuilder::fill();
            if value >= 0.999 {
                pie.move_to(at(r, top));
                pie.arc_to(radii, px(0.), false, true, at(r, top + PI));
                pie.arc_to(radii, px(0.), false, true, at(r, top));
            } else {
                pie.move_to(c);
                pie.line_to(at(r, top));
                pie.arc_to(radii, px(0.), value > 0.5, true, at(r, top + value * TAU));
                pie.close();
            }
            if let Ok(p) = pie.build() {
                window.paint_path(p, fill);
            }
        },
    )
    .size(px(size))
}

impl RenderOnce for ProgressRing {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::colors(cx);
        let to = self.value;
        let base = div().size(px(layout::RING)).flex_shrink_0();
        match self.tween {
            Some((from, g)) if !motion::reduced() => base
                .with_animation(
                    eid("ring", g, 0),
                    motion::animation(Speed::Slow, Curve::Standard),
                    move |el, d| el.child(pie_canvas(from + (to - from) * d, c.control, c.done)),
                )
                .into_any_element(),
            _ => base
                .child(pie_canvas(to, c.control, c.done))
                .into_any_element(),
        }
    }
}

/// Floating message at the bottom of the panel, optionally with an action and its key.
/// Animates in once per `id`.
#[derive(IntoElement)]
pub struct Toast {
    id: u64,
    icon: Option<IconName>,
    message: SharedString,
    action: Option<(SharedString, SharedString, OnClick)>,
}

impl Toast {
    pub fn new(id: u64, message: impl Into<SharedString>) -> Self {
        Self {
            id,
            icon: None,
            message: message.into(),
            action: None,
        }
    }
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        keys: impl Into<SharedString>,
        f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), keys.into(), Box::new(f)));
        self
    }
}

impl RenderOnce for Toast {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let inner = layout::TOAST;
        overlay_surface(theme)
            .rounded_full()
            .relative()
            .child(
                h_flex()
                    .h(px(inner))
                    .pl(px(layout::ROW_PAD + layout::STACK))
                    .pr(px((inner - layout::BUTTON_SM) / 2.))
                    .gap(px(layout::GAP))
                    .when_some(self.icon, |el, icon| el.child(Icon::new(icon).small()))
                    .child(Label::callout(self.message))
                    .when_some(self.action, |el, (label, keys, f)| {
                        el.child(
                            Button::ghost(("toast-action", self.id), label)
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Ghost)
                                .icon(IconName::Undo2)
                                .kbd(keys)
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

/// Empty list: icon in a soft circle, title, hint, optional action. `celebrate()` swaps
/// the icon for the lime brand mark — the "everything is done" moment.
#[derive(IntoElement)]
pub struct EmptyState {
    icon: IconName,
    celebrate: bool,
    title: SharedString,
    body: SharedString,
    action: Option<Button>,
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
            celebrate: false,
            title: title.into(),
            body: body.into(),
            action: None,
            key: 0,
        }
    }
    pub fn celebrate(mut self, on: bool) -> Self {
        self.celebrate = on;
        self
    }
    pub fn action(mut self, button: Option<Button>) -> Self {
        self.action = button;
        self
    }
    /// Replays the entrance animation when the key changes (e.g. filter switch).
    pub fn key(mut self, key: u64) -> Self {
        self.key = key;
        self
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::colors(cx);
        v_flex()
            .items_center()
            .py(px(layout::SECTION_GAP * 3.))
            .gap(px(layout::STACK))
            .child(div().mb(px(layout::STACK)).child(if self.celebrate {
                BrandMark::new(layout::EMPTY_ICON)
                    .identity()
                    .into_any_element()
            } else {
                div()
                    .size(px(layout::EMPTY_ICON))
                    .rounded_full()
                    .bg(c.hover)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(Icon::new(self.icon))
                    .into_any_element()
            }))
            .child(Label::headline(self.title))
            .child(Label::callout(self.body).tone(Tone::Secondary))
            .when_some(self.action, |el, b| {
                el.child(div().mt(px(layout::STACK)).child(b))
            })
            .with_animation(
                eid("empty", self.key, 0),
                motion::animation(Speed::Slow, Curve::Decelerate),
                |el, d| el.opacity(d).top(px(motion::travel(6., d))),
            )
    }
}

/// Fades its content in when `key` changes (e.g. switching lists); 0 = no animation.
#[derive(IntoElement)]
pub struct Fade {
    key: u64,
    children: Vec<AnyElement>,
}

impl Fade {
    pub fn new(key: u64) -> Self {
        Self {
            key,
            children: Vec::new(),
        }
    }
    pub fn children(mut self, els: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(els.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl RenderOnce for Fade {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let content = v_flex().children(self.children);
        match self.key {
            0 => content.into_any_element(),
            k => content
                .with_animation(
                    eid("fade", k, 0),
                    motion::animation(Speed::Fast, Curve::Standard),
                    |el, d| el.opacity(d),
                )
                .into_any_element(),
        }
    }
}
