use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{prelude::FluentBuilder as _, *};

use super::{Button, Checkbox, Glyph, IconButton, Label, OnClick};
use crate::IconName;
use crate::theme::{
    Palette, TypeScale as _, eid, hairline_divider, layout, line, mix,
    motion::{self, Curve, Speed},
    radius, size,
};
use crate::tokens::surface;

/// Hairline inside a card. `item()` aligns with the row text column; `section()`
/// separates parts of a card. Never edge to edge.
#[derive(IntoElement)]
pub struct Divider {
    inset: f32,
}

impl Divider {
    /// Between rows: starts at the text keyline.
    pub fn item() -> Self {
        Self {
            inset: layout::TEXT,
        }
    }
    /// Between parts of a card: starts at the surface inset.
    pub fn section() -> Self {
        Self {
            inset: layout::INSET,
        }
    }
}

impl RenderOnce for Divider {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        hairline_divider(&Palette::get(), px(self.inset))
    }
}

/// Row entry/exit animation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowAnimation {
    None,
    /// Fade in and rise 8px; replays when the generation changes.
    Enter(u64),
    /// Fade out in the first half, collapse height over the whole duration.
    Leave,
}

type OnHover = Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// A todo row: checkbox, title, up to two trailing actions. Actions are only passed
/// when they should be visible (no invisible click targets); empty slots keep the
/// trailing edge stable.
#[derive(IntoElement)]
pub struct ListRow {
    id: u64,
    checkbox: Option<Checkbox>,
    title: SharedString,
    done: bool,
    done_animation: Option<u64>,
    actions: [Option<IconButton>; 2],
    selected: bool,
    divider: bool,
    animation: RowAnimation,
    on_hover: Option<OnHover>,
    on_click: Option<OnClick>,
}

impl ListRow {
    pub fn new(id: u64, title: impl Into<SharedString>) -> Self {
        Self {
            id,
            checkbox: None,
            title: title.into(),
            done: false,
            done_animation: None,
            actions: [None, None],
            selected: false,
            divider: false,
            animation: RowAnimation::None,
            on_hover: None,
            on_click: None,
        }
    }
    pub fn checkbox(mut self, checkbox: Checkbox) -> Self {
        self.checkbox = Some(checkbox);
        self
    }
    /// Done rows use secondary text with a strike; `animation` fades the colour once.
    pub fn done(mut self, done: bool, animation: Option<u64>) -> Self {
        self.done = done;
        self.done_animation = animation;
        self
    }
    pub fn actions(mut self, first: Option<IconButton>, second: Option<IconButton>) -> Self {
        self.actions = [first, second];
        self
    }
    /// Keyboard selection (focus-visible only).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    /// Draw the item divider above this row (all rows except the first).
    pub fn divider(mut self, divider: bool) -> Self {
        self.divider = divider;
        self
    }
    pub fn animation(mut self, animation: RowAnimation) -> Self {
        self.animation = animation;
        self
    }
    pub fn on_hover(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_hover = Some(Box::new(f));
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl RenderOnce for ListRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = Palette::get();
        let id = self.id;

        let title = div()
            .flex_1()
            .min_w_0()
            .truncate()
            .t_body()
            .when(self.done, |el| el.line_through());
        let title = match (self.done, self.done_animation) {
            (true, Some(g)) => title
                .child(self.title)
                .with_animation(
                    eid("title", id, g),
                    motion::animation(Speed::Base, Curve::Standard),
                    move |el, d| el.text_color(mix(p.text_primary, p.text_secondary, d)),
                )
                .into_any_element(),
            (true, None) => title
                .text_color(p.text_secondary)
                .child(self.title)
                .into_any_element(),
            (false, _) => title
                .text_color(p.text_primary)
                .child(self.title)
                .into_any_element(),
        };

        let [first, second] = self.actions;
        let slot = |b: Option<IconButton>| match b {
            Some(b) => b.into_any_element(),
            None => div()
                .size(px(layout::CONTROL))
                .flex_shrink_0()
                .into_any_element(),
        };

        // Highlight is an inset chip: GPUI clips to rectangles, so an edge-to-edge row
        // background would square off the card's rounded corners (docs/DECISIONS.md).
        let row = line(
            size::ROW,
            self.checkbox.map(IntoElement::into_any_element),
            true,
        )
        .id(eid("row", id, 0))
        .relative()
        .rounded(radius::CHIP)
        .map(|el| {
            if self.selected {
                // Keyboard focus: hover tone + a cream bar on the leading edge.
                el.bg(p.hover).child(
                    div()
                        .absolute()
                        .left_0()
                        .top_3()
                        .bottom_3()
                        .w(px(2.))
                        .rounded_r(px(1.))
                        .bg(p.text_primary),
                )
            } else {
                el.hover(move |s| s.bg(p.hover))
            }
        })
        .when_some(self.on_hover, |el, f| el.on_hover(f))
        .when_some(self.on_click, |el, f| el.on_click(f))
        .child(title)
        .child(
            h_flex()
                .flex_shrink_0()
                .child(slot(first))
                .child(slot(second)),
        );
        let row = div()
            .px(px(layout::HIGHLIGHT_INSET))
            .flex_shrink_0()
            .child(row);

        let row_h = size::ROW
            + if self.divider {
                surface::STROKE_WIDTH
            } else {
                0.
            };
        let item = v_flex()
            .relative()
            .flex_shrink_0()
            .overflow_hidden()
            .when(self.divider, |el| el.child(Divider::item()))
            .child(row);

        match self.animation {
            RowAnimation::None => item.into_any_element(),
            RowAnimation::Enter(g) => item
                .with_animation(
                    eid("enter", id, g),
                    motion::animation(Speed::Slow, Curve::Decelerate),
                    |el, d| el.opacity(d).top(px(motion::travel(8., d))),
                )
                .into_any_element(),
            // Standard, not accelerate: accelerate "waits" then pops (docs/DECISIONS.md).
            RowAnimation::Leave => item
                .with_animation(
                    eid("leave", id, 0),
                    motion::animation(Speed::Base, Curve::Standard),
                    move |el, d| el.opacity((1. - d * 2.).max(0.)).h(px(row_h * (1. - d))),
                )
                .into_any_element(),
        }
    }
}

/// Collapsible group header inside a card ("ĐÃ XONG · 2").
#[derive(IntoElement)]
pub struct SectionHeader {
    id: ElementId,
    label: SharedString,
    open: bool,
    divider: bool,
    on_toggle: Option<OnClick>,
}

impl SectionHeader {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            open: true,
            divider: false,
            on_toggle: None,
        }
    }
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
    pub fn divider(mut self, divider: bool) -> Self {
        self.divider = divider;
        self
    }
    pub fn on_toggle(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Box::new(f));
        self
    }
}

impl RenderOnce for SectionHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = Palette::get();
        v_flex()
            .when(self.divider, |el| el.child(Divider::section()))
            .child(
                div().px(px(layout::HIGHLIGHT_INSET)).child(
                    line(
                        layout::SECTION_ROW,
                        Some(
                            Glyph::new(if self.open {
                                IconName::ChevronDown
                            } else {
                                IconName::ChevronRight
                            })
                            .size(14.)
                            .into_any_element(),
                        ),
                        true,
                    )
                    .id(self.id)
                    .rounded(radius::CHIP)
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.hover))
                    .child(Label::overline(self.label))
                    .when_some(self.on_toggle, |el, f| el.on_click(f)),
                ),
            )
    }
}

/// Bottom bar of a card: summary on the left, quiet actions on the right.
#[derive(IntoElement)]
pub struct ListFooter {
    summary: SharedString,
    actions: Vec<Button>,
}

impl ListFooter {
    pub fn new(summary: impl Into<SharedString>) -> Self {
        Self {
            summary: summary.into(),
            actions: Vec::new(),
        }
    }
    pub fn action(mut self, button: Option<Button>) -> Self {
        self.actions.extend(button);
        self
    }
}

impl RenderOnce for ListFooter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        v_flex().child(Divider::section()).child(
            line(layout::FOOTER_ROW, None, false)
                .child(div().flex_1().child(Label::caption(self.summary)))
                .child(h_flex().gap(px(layout::TIGHT)).children(self.actions)),
        )
    }
}
