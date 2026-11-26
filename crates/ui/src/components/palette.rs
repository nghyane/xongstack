use gpui_kit::component::input::InputState;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{prelude::FluentBuilder as _, *};

use super::{Icon, Kbd, Label, OnClick, TextField, Tone};
use crate::IconName;
use crate::theme::{
    Theme, eid, layout, line,
    motion::{self, Curve, Speed},
    overlay_surface, radius,
};

/// One command in the palette.
pub struct PaletteItem {
    group: SharedString,
    icon: IconName,
    label: SharedString,
    keys: Option<SharedString>,
    selected: bool,
    on_click: Option<OnClick>,
}

impl PaletteItem {
    pub fn new(
        group: impl Into<SharedString>,
        icon: IconName,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            group: group.into(),
            icon,
            label: label.into(),
            keys: None,
            selected: false,
            on_click: None,
        }
    }
    pub fn keys(mut self, keys: Option<impl Into<SharedString>>) -> Self {
        self.keys = keys.map(Into::into);
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

/// Command palette (Ctrl K): query field, grouped commands, key hints. Stateless: the
/// screen owns the query, the filtering and the selection.
#[derive(IntoElement)]
pub struct CommandPalette {
    query: Entity<InputState>,
    items: Vec<PaletteItem>,
    empty: SharedString,
}

impl CommandPalette {
    pub fn new(query: &Entity<InputState>) -> Self {
        Self {
            query: query.clone(),
            items: Vec::new(),
            empty: "Không có lệnh phù hợp".into(),
        }
    }
    pub fn items(mut self, items: impl IntoIterator<Item = PaletteItem>) -> Self {
        self.items.extend(items);
        self
    }
}

impl RenderOnce for CommandPalette {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let c = theme.colors;
        // Items sit TIGHT inside the panel so their highlight never touches its edge; the
        // query line is shifted by the same amount so every icon shares one column.
        let inset = layout::TIGHT;
        let mut list = v_flex().p(px(inset));
        let mut group: Option<SharedString> = None;
        let empty = self.items.is_empty();
        for (i, item) in self.items.into_iter().enumerate() {
            if group.as_ref() != Some(&item.group) {
                list = list.child(
                    div()
                        .h(px(layout::GROUP_ROW))
                        .pl(px(layout::TEXT))
                        .flex()
                        .items_end()
                        .pb(px(layout::TIGHT))
                        .child(Label::caption_strong(item.group.clone())),
                );
                group = Some(item.group.clone());
            }
            list = list.child(
                line(
                    layout::PALETTE_ROW,
                    Some(Icon::new(item.icon).into_any_element()),
                )
                .id(eid("palette-item", i as u64, 0))
                .rounded(radius::MD)
                .cursor_pointer()
                .map(|el| {
                    if item.selected {
                        el.bg(c.selected)
                    } else {
                        el.hover(move |s| s.bg(c.hover))
                    }
                })
                .when_some(item.on_click, |el, f| el.on_click(f))
                .child(div().flex_1().child(Label::callout(item.label)))
                .when_some(item.keys, |el, k| el.child(Kbd::new(k))),
            );
        }
        if empty {
            list = list.child(
                div()
                    .h(px(layout::PALETTE_ROW * 2.))
                    .flex()
                    .items_center()
                    .pl(px(layout::TEXT))
                    .child(Label::callout(self.empty).tone(Tone::Secondary)),
            );
        }

        overlay_surface(theme)
            .w(px(layout::PALETTE))
            .overflow_hidden()
            .child(
                line(
                    layout::PALETTE_INPUT,
                    Some(Icon::new(IconName::Search).into_any_element()),
                )
                .pl(px(inset + layout::ROW_PAD))
                .pr(px(inset + layout::ROW_PAD))
                .child(TextField::inline(&self.query))
                .child(Kbd::new("Esc")),
            )
            .child(div().h(px(1.)).bg(c.border))
            .child(
                div()
                    .id("palette-list")
                    .max_h(px(
                        layout::PALETTE_ROW * layout::PALETTE_MAX_ROWS + layout::GROUP_ROW * 2.
                    ))
                    .overflow_y_scroll()
                    .child(list),
            )
            .child(div().h(px(1.)).bg(c.border))
            .child(
                h_flex()
                    .h(px(layout::GROUP_ROW))
                    .pl(px(inset + layout::ROW_PAD))
                    .gap(px(layout::GAP))
                    .child(Label::caption("↑↓ chọn").tone(Tone::Tertiary))
                    .child(Label::caption("Enter chạy").tone(Tone::Tertiary))
                    .child(Label::caption("Esc đóng").tone(Tone::Tertiary)),
            )
            .with_animation(
                "palette-in",
                motion::animation(Speed::Fast, Curve::Decelerate),
                |el, d| el.opacity(d).top(px(motion::travel(-6., d))),
            )
    }
}
