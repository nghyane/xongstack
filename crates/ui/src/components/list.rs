use std::rc::Rc;

use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenu};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{prelude::FluentBuilder as _, *};

use super::{Button, Checkbox, Icon, IconButton, Label, OnClick, Tone};
use crate::IconName;
use crate::theme::{
    TextRole, Theme, TypeScale as _, eid, layout, line,
    motion::{self, Curve, Speed},
    radius,
};

/// Builds a row's context menu (right click).
pub type RowMenu =
    Rc<dyn Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static>;

/// Row entry/exit animation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowAnimation {
    None,
    /// Fade in and rise 8px; replays when the generation changes.
    Enter(u64),
    /// Fade out in the first half, collapse the height over the whole duration.
    Leave,
}

type OnHover = Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>;
type OnMouse = Box<dyn Fn(&MouseDownEvent, &mut Window, &mut App) + 'static>;

/// A task row: checkbox, title (or an inline editor), trailing actions. Actions are
/// passed only when they should be visible — hidden actions are not rendered.
#[derive(IntoElement)]
pub struct ListRow {
    id: u64,
    checkbox: Option<Checkbox>,
    title: SharedString,
    done: bool,
    done_animation: Option<u64>,
    editor: Option<AnyElement>,
    actions: Vec<IconButton>,
    selected: bool,
    animation: RowAnimation,
    menu: Option<RowMenu>,
    on_hover: Option<OnHover>,
    on_click: Option<OnClick>,
    on_right_mouse_down: Option<OnMouse>,
}

impl ListRow {
    pub fn new(id: u64, title: impl Into<SharedString>) -> Self {
        Self {
            id,
            checkbox: None,
            title: title.into(),
            done: false,
            done_animation: None,
            editor: None,
            actions: Vec::new(),
            selected: false,
            animation: RowAnimation::None,
            menu: None,
            on_hover: None,
            on_click: None,
            on_right_mouse_down: None,
        }
    }
    pub fn checkbox(mut self, checkbox: Checkbox) -> Self {
        self.checkbox = Some(checkbox);
        self
    }
    /// Done rows: secondary text with a strike; `animation` fades the colour once.
    pub fn done(mut self, done: bool, animation: Option<u64>) -> Self {
        self.done = done;
        self.done_animation = animation;
        self
    }
    /// Replace the title with an editor (inline rename).
    pub fn editor(mut self, editor: Option<impl IntoElement>) -> Self {
        self.editor = editor.map(IntoElement::into_any_element);
        self
    }
    pub fn action(mut self, button: Option<IconButton>) -> Self {
        self.actions.extend(button);
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn animation(mut self, animation: RowAnimation) -> Self {
        self.animation = animation;
        self
    }
    pub fn menu(mut self, menu: RowMenu) -> Self {
        self.menu = Some(menu);
        self
    }
    pub fn on_hover(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_hover = Some(Box::new(f));
        self
    }
    /// Click (check `ClickEvent::click_count()` for double-click).
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
    /// Right button pressed (select the row before its context menu opens).
    pub fn on_right_mouse_down(
        mut self,
        f: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_right_mouse_down = Some(Box::new(f));
        self
    }
}

impl RenderOnce for ListRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let c = theme.colors;
        let ring_shadow = theme.overlay_shadow_with_ring(c.control);
        let id = self.id;
        let editing = self.editor.is_some();

        let title = match self.editor {
            Some(editor) => editor,
            None => {
                let title = div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_role(TextRole::Body)
                    .when(self.done, |el| el.line_through());
                match (self.done, self.done_animation) {
                    (true, Some(g)) => title
                        .child(self.title)
                        .with_animation(
                            eid("title", id, g),
                            motion::animation(Speed::Base, Curve::Standard),
                            move |el, d| {
                                el.text_color(crate::theme::motion::mix(
                                    c.text,
                                    c.text_secondary,
                                    d,
                                ))
                            },
                        )
                        .into_any_element(),
                    (true, None) => title
                        .text_color(c.text_secondary)
                        .child(self.title)
                        .into_any_element(),
                    (false, _) => title
                        .text_color(c.text)
                        .child(self.title)
                        .into_any_element(),
                }
            }
        };

        let row = line(
            layout::ROW,
            self.checkbox.map(IntoElement::into_any_element),
        )
        .id(eid("row", id, 0))
        .rounded(radius::MD)
        .map(|el| {
            if editing {
                // Same language as a focused floating field: lifted, 1px control ring.
                el.bg(c.raised).shadow(ring_shadow.clone())
            } else if self.selected {
                el.bg(c.selected)
            } else {
                el.hover(move |s| s.bg(c.hover))
            }
        })
        .when_some(self.on_hover, |el, f| el.on_hover(f))
        .when_some(self.on_click, |el, f| el.on_click(f))
        .when_some(self.on_right_mouse_down, |el, f| {
            el.on_mouse_down(MouseButton::Right, f)
        })
        .child(title)
        .when(!self.actions.is_empty(), |el| {
            el.child(h_flex().flex_shrink_0().children(self.actions))
        });
        let row = match self.menu {
            Some(menu) => row
                .context_menu(move |m, w, cx| menu(m, w, cx))
                .into_any_element(),
            None => row.into_any_element(),
        };

        let item = v_flex().relative().flex_shrink_0().child(row);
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
                .overflow_hidden()
                .with_animation(
                    eid("leave", id, 0),
                    motion::animation(Speed::Base, Curve::Standard),
                    |el, d| {
                        el.opacity((1. - d * 2.).max(0.))
                            .h(px(layout::ROW * (1. - d)))
                    },
                )
                .into_any_element(),
        }
    }
}

/// Collapsible group header ("Đã xong · 2") with an optional action on the right.
#[derive(IntoElement)]
pub struct GroupHeader {
    id: ElementId,
    label: SharedString,
    count: usize,
    open: bool,
    action: Option<Button>,
    on_toggle: Option<OnClick>,
}

impl GroupHeader {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, count: usize) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            count,
            open: true,
            action: None,
            on_toggle: None,
        }
    }
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
    pub fn action(mut self, button: Option<Button>) -> Self {
        self.action = button;
        self
    }
    pub fn on_toggle(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Box::new(f));
        self
    }
}

impl RenderOnce for GroupHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::colors(cx);
        let chevron = Icon::new(if self.open {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        })
        .small();
        line(layout::GROUP_ROW, Some(chevron.into_any_element()))
            .id(self.id)
            .rounded(radius::MD)
            .cursor_pointer()
            .hover(move |s| s.bg(c.hover))
            .when_some(self.on_toggle, |el, f| el.on_click(f))
            .child(
                h_flex()
                    .flex_1()
                    .gap(px(layout::STACK))
                    .child(Label::caption_strong(self.label))
                    .child(Label::caption(self.count.to_string()).tone(Tone::Tertiary)),
            )
            // The action must not toggle the group.
            .when_some(self.action, |el, button| {
                el.child(
                    div()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(button),
                )
            })
    }
}
