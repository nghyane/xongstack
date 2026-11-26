use gpui_kit::component::Icon;
use gpui_kit::{prelude::FluentBuilder as _, *};

use super::OnClick;
use crate::IconName;
use crate::theme::{
    Palette, eid, mix,
    motion::{self, Curve, Speed},
    size,
};

/// Round checkbox. Open: 1pt `control` ring. Done: cream fill + black check.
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
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = Palette::get();
        let id = self.id;
        let base = div()
            .id(eid("check", id, 0))
            .size(px(size::CHECKBOX))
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
                .border_1()
                .border_color(p.control)
                .hover(move |s| s.border_color(p.text_primary))
                .into_any_element();
        }
        match self.animate {
            Some(g) => base
                .child(
                    Icon::new(IconName::Check)
                        .size(px(13.))
                        .text_color(p.on_primary)
                        .with_animation(
                            eid("check-icon", id, g),
                            motion::animation(Speed::Base, Curve::Spring),
                            |icon, d| icon.size(px(13. * motion::scale(0.4, d))),
                        ),
                )
                .with_animation(
                    eid("check-fill", id, g),
                    motion::animation(Speed::Base, Curve::Standard),
                    move |el, d| el.bg(mix(p.raised_fill, p.text_primary, d)),
                )
                .into_any_element(),
            None => base
                .bg(p.text_primary)
                .child(
                    Icon::new(IconName::Check)
                        .size(px(13.))
                        .text_color(p.on_primary),
                )
                .into_any_element(),
        }
    }
}
