use gpui_kit::component::Icon as SvgIcon;
use gpui_kit::{prelude::FluentBuilder as _, *};

use super::OnClick;
use crate::IconName;
use crate::theme::{
    Theme, eid, layout,
    motion::{self, Curve, Speed},
};
use crate::tokens::icon;

/// Round checkbox — the brand moment.
/// - Open: 1.5px ring in `control`. Hover previews the result: ring turns `text` and a
///   faint check appears, so it reads "click to finish".
/// - Done: `done` fill + bold `on_done` check (jade + white check in light, light jade + dark check in dark),
///   check pops once per `animate(Some(generation))`.
/// - Hit area is the 28px control square, wider than the 20px circle you see.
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

fn check(color: Hsla) -> SvgIcon {
    SvgIcon::default()
        .path(IconName::CheckBold.path())
        .size(px(icon::CHECK_SIZE))
        .text_color(color)
}

impl RenderOnce for Checkbox {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::colors(cx);
        let id = self.id;
        let group: SharedString = format!("checkbox-{id}").into();
        let circle = div()
            .size(px(layout::CHECKBOX))
            .flex_shrink_0()
            .rounded_full()
            .flex()
            .items_center()
            .justify_center();
        let circle = if !self.checked {
            circle
                .border(px(icon::STROKE))
                .border_color(c.control)
                .group_hover(group.clone(), move |s| s.border_color(c.text))
                // Preview of the result, only while hovered.
                .child(
                    div()
                        .opacity(0.)
                        .group_hover(group.clone(), |s| s.opacity(1.))
                        .child(check(c.control)),
                )
                .into_any_element()
        } else {
            match self.animate {
                Some(g) => circle
                    .child(check(c.on_done).with_animation(
                        eid("check-icon", id, g),
                        motion::animation(Speed::Base, Curve::Spring),
                        |i, d| i.size(px(icon::CHECK_SIZE * motion::scale(0.4, d))),
                    ))
                    .with_animation(
                        eid("check-fill", id, g),
                        motion::animation(Speed::Base, Curve::Standard),
                        move |el, d| el.bg(c.done.opacity(d)),
                    )
                    .into_any_element(),
                None => circle.bg(c.done).child(check(c.on_done)).into_any_element(),
            }
        };
        div()
            .id(eid("check", id, 0))
            .group(group)
            .size(px(layout::CONTROL))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .when_some(self.on_toggle, |el, f| {
                el.on_click(move |e, window, cx| {
                    cx.stop_propagation();
                    f(e, window, cx);
                })
            })
            .child(circle)
    }
}
