use gpui_kit::component::Icon as LucideIcon;
use gpui_kit::{prelude::FluentBuilder as _, *};

use super::OnClick;
use crate::IconName;
use crate::theme::{
    Theme, eid, layout,
    motion::{self, Curve, Speed},
};

/// Round checkbox. Open: ring in `control` (hover: text). Done: the brand moment —
/// `done` fill + `on_done` check (black + lime in light, lime + black in dark).
/// `animate(Some(generation))` plays the completion animation once per generation.
#[derive(IntoElement)]
pub struct Checkbox {
    id: u64,
    checked: bool,
    animate: Option<u64>,
    on_toggle: Option<OnClick>,
}

impl Checkbox {
    pub fn new(id: u64, checked: bool) -> Self {
        Self {
            id,
            checked,
            animate: None,
            on_toggle: None,
        }
    }
    pub fn animate(mut self, generation: Option<u64>) -> Self {
        self.animate = generation;
        self
    }
    pub fn on_toggle(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Box::new(f));
        self
    }
}

impl RenderOnce for Checkbox {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::colors(cx);
        let id = self.id;
        let check = 12.;
        let base = div()
            .id(eid("check", id, 0))
            .size(px(layout::CHECKBOX))
            .flex_shrink_0()
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .when_some(self.on_toggle, |el, f| {
                el.on_click(move |e, window, cx| {
                    cx.stop_propagation();
                    f(e, window, cx);
                })
            });
        if !self.checked {
            return base
                .border(px(1.5))
                .border_color(c.control)
                .hover(move |s| s.border_color(c.accent))
                .into_any_element();
        }
        let icon = LucideIcon::new(IconName::Check)
            .size(px(check))
            .text_color(c.on_done);
        match self.animate {
            Some(g) => base
                .child(icon.with_animation(
                    eid("check-icon", id, g),
                    motion::animation(Speed::Base, Curve::Spring),
                    move |i, d| i.size(px(check * motion::scale(0.4, d))),
                ))
                .with_animation(
                    eid("check-fill", id, g),
                    motion::animation(Speed::Base, Curve::Standard),
                    move |el, d| el.bg(c.done.opacity(d)),
                )
                .into_any_element(),
            None => base.bg(c.done).child(icon).into_any_element(),
        }
    }
}
