use gpui_kit::component::h_flex;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{prelude::FluentBuilder as _, *};

use super::{Glyph, OnClick};
use crate::theme::{Palette, Surface as _, TypeScale as _, layout, radius};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Cream fill, black label. Disabled: ghost ring + tertiary label (same shape).
    Primary,
    /// Label-only action (footer actions).
    Quiet,
}

/// A labelled button. Primary actions are cream; there is no accent button by design.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    kind: Kind,
    disabled: bool,
    on_click: Option<OnClick>,
}

impl Button {
    pub fn primary(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: Kind::Primary,
            disabled: false,
            on_click: None,
        }
    }
    pub fn quiet(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: Kind::Quiet,
            disabled: false,
            on_click: None,
        }
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = Palette::get();
        let base = h_flex().id(self.id).items_center().justify_center();
        let el = match self.kind {
            Kind::Primary => base
                .h(px(layout::BUTTON))
                .px(px(layout::INSET))
                .rounded_full()
                .t_secondary()
                .font_weight(FontWeight::SEMIBOLD)
                .map(|el| {
                    if self.disabled {
                        el.primary_disabled(&p)
                    } else {
                        el.primary(&p).border_1().border_color(p.text_primary)
                    }
                }),
            Kind::Quiet => base
                .h(px(layout::QUIET_BUTTON))
                .px(px(layout::STACK))
                .rounded(radius::CHIP)
                .t_caption()
                .font_weight(FontWeight::MEDIUM)
                .text_color(if self.disabled {
                    p.text_tertiary
                } else {
                    p.text_secondary
                })
                .when(!self.disabled, |el| {
                    el.hover(move |s| s.bg(p.hover).text_color(p.text_primary))
                }),
        };
        el.when(self.disabled, |el| el.cursor_default())
            .when(!self.disabled, |el| {
                el.cursor_pointer()
                    .when(self.kind == Kind::Primary, |el| {
                        el.hover(|s| s.opacity(0.9))
                    })
                    .when_some(self.on_click, |el, f| el.on_click(f))
            })
            .child(self.label)
    }
}

/// Square icon action used inside rows. Clicks never reach the row behind it.
#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    glyph: Glyph,
    tooltip: Option<SharedString>,
    on_click: Option<OnClick>,
}

impl IconButton {
    pub fn new(id: impl Into<ElementId>, glyph: Glyph) -> Self {
        Self {
            id: id.into(),
            glyph,
            tooltip: None,
            on_click: None,
        }
    }
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl RenderOnce for IconButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = Palette::get();
        div()
            .id(self.id)
            .size(px(layout::CONTROL))
            .flex_shrink_0()
            .rounded(radius::CHIP)
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(move |s| s.bg(p.hover))
            .when_some(self.tooltip, |el, text| {
                el.tooltip(move |window, cx| Tooltip::new(text.clone()).build(window, cx))
            })
            .when_some(self.on_click, |el, f| {
                el.on_click(move |e, window, cx| {
                    cx.stop_propagation();
                    f(e, window, cx);
                })
            })
            .child(self.glyph)
    }
}
