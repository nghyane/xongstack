use gpui_kit::component::h_flex;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{prelude::FluentBuilder as _, *};

use super::{Icon, Label, OnClick, Tone};
use crate::IconName;
use crate::theme::{TextRole, Theme, TypeScale as _, layout, radius};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonVariant {
    /// The one main action of a view: accent fill.
    Primary,
    /// Bordered, for secondary actions next to a primary one.
    Secondary,
    /// Text only, background on hover — toolbars, group actions, toasts.
    Ghost,
    /// Ghost in the danger colour (destructive, undoable).
    Danger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonSize {
    Sm,
    Md,
}

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    variant: ButtonVariant,
    size: ButtonSize,
    icon: Option<IconName>,
    kbd: Option<SharedString>,
    disabled: bool,
    full_width: bool,
    on_click: Option<OnClick>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: ButtonVariant::Secondary,
            size: ButtonSize::Md,
            icon: None,
            kbd: None,
            disabled: false,
            full_width: false,
            on_click: None,
        }
    }
    pub fn primary(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self::new(id, label).variant(ButtonVariant::Primary)
    }
    pub fn ghost(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self::new(id, label).variant(ButtonVariant::Ghost)
    }
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
    /// Shortcut hint shown inside the button ("Ctrl K").
    pub fn kbd(mut self, keys: impl Into<SharedString>) -> Self {
        self.kbd = Some(keys.into());
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Stretch to the container and lay out like a list line: icon in the leading
    /// column, label on the text keyline (e.g. the sidebar search button).
    pub fn full_width(mut self, on: bool) -> Self {
        self.full_width = on;
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::colors(cx);
        let (h, pad) = match self.size {
            ButtonSize::Sm => (layout::BUTTON_SM, layout::STACK),
            ButtonSize::Md => (layout::BUTTON, layout::GAP),
        };
        let (fg, icon_tone) = match (self.variant, self.disabled) {
            (_, true) => (c.text_tertiary, Tone::Tertiary),
            (ButtonVariant::Primary, _) => (c.on_accent, Tone::OnAccent),
            (ButtonVariant::Secondary, _) => (c.text, Tone::Icon),
            (ButtonVariant::Ghost, _) => (c.text_secondary, Tone::Icon),
            (ButtonVariant::Danger, _) => (c.danger, Tone::Danger),
        };
        // A bordered button's 1px border sits inside it: subtract it from the padding.
        let border = if self.variant == ButtonVariant::Secondary {
            1.
        } else {
            0.
        };
        let (pad, gap) = if self.full_width {
            (layout::ROW_PAD - border, layout::GAP)
        } else {
            (pad, layout::STACK)
        };
        let icon = self.icon.map(|icon| {
            let icon = Icon::new(icon).tone(icon_tone);
            if self.full_width {
                div()
                    .w(px(layout::LEADING))
                    .flex()
                    .justify_center()
                    .child(icon)
                    .into_any_element()
            } else {
                icon.into_any_element()
            }
        });
        h_flex()
            .id(self.id)
            .h(px(h))
            .px(px(pad))
            .gap(px(gap))
            .flex_shrink_0()
            .rounded(radius::MD)
            .text_role(TextRole::CalloutStrong)
            .text_color(fg)
            .map(|el| {
                if self.full_width {
                    el.w_full()
                } else {
                    el.justify_center()
                }
            })
            .map(|el| match (self.variant, self.disabled) {
                (ButtonVariant::Primary, true) => el.bg(c.hover),
                (ButtonVariant::Primary, false) => el.bg(c.accent).hover(|s| s.opacity(0.92)),
                (ButtonVariant::Secondary, d) => el
                    .bg(c.surface)
                    .border_1()
                    .border_color(c.border)
                    .when(!d, |el| el.hover(move |s| s.bg(c.hover))),
                (_, false) => el.hover(move |s| s.bg(c.hover).text_color(c.text)),
                (_, true) => el,
            })
            .map(|el| {
                if self.disabled {
                    el.cursor_default()
                } else {
                    el.cursor_pointer()
                }
            })
            .children(icon)
            .child(
                div()
                    .when(self.full_width, |el| el.flex_1())
                    .child(self.label),
            )
            .when_some(self.kbd, |el, keys| {
                el.child(
                    Kbd::new(keys)
                        .on_accent(self.variant == ButtonVariant::Primary && !self.disabled),
                )
            })
            .when(!self.disabled, |el| {
                el.when_some(self.on_click, |el, f| el.on_click(f))
            })
    }
}

/// Square icon action (row actions, toolbars). Clicks never reach the row behind it.
#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    icon: Icon,
    filled: bool,
    tooltip: Option<SharedString>,
    on_click: Option<OnClick>,
}

impl IconButton {
    pub fn new(id: impl Into<ElementId>, icon: Icon) -> Self {
        Self {
            id: id.into(),
            icon,
            filled: false,
            tooltip: None,
            on_click: None,
        }
    }
    /// Round, accent-filled: the one action of a floating field (send / add).
    pub fn filled(mut self) -> Self {
        self.filled = true;
        self.icon = self.icon.tone(Tone::OnAccent);
        self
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
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::colors(cx);
        div()
            .id(self.id)
            .size(px(layout::CONTROL))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .map(|el| {
                if self.filled {
                    el.rounded_full().bg(c.accent).hover(|s| s.opacity(0.85))
                } else {
                    el.rounded(radius::MD).hover(move |s| s.bg(c.hover))
                }
            })
            .when_some(self.tooltip, |el, text| {
                el.tooltip(move |window, cx| Tooltip::new(text.clone()).build(window, cx))
            })
            .when_some(self.on_click, |el, f| {
                el.on_click(move |e, window, cx| {
                    cx.stop_propagation();
                    f(e, window, cx);
                })
            })
            .child(self.icon)
    }
}

/// Keyboard shortcut hint ("Ctrl K", "Enter").
#[derive(IntoElement)]
pub struct Kbd {
    keys: SharedString,
    on_accent: bool,
}

impl Kbd {
    pub fn new(keys: impl Into<SharedString>) -> Self {
        Self {
            keys: keys.into(),
            on_accent: false,
        }
    }
    /// Inside an accent-filled control (primary button).
    pub fn on_accent(mut self, on: bool) -> Self {
        self.on_accent = on;
        self
    }
}

impl RenderOnce for Kbd {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::colors(cx);
        div()
            .h(px(layout::KBD))
            .px(px(layout::STACK - 2.))
            .flex()
            .items_center()
            .flex_shrink_0()
            .rounded(radius::XS)
            .bg(if self.on_accent {
                c.on_accent.opacity(0.16)
            } else {
                c.hover
            })
            .child(Label::caption(self.keys).tone(if self.on_accent {
                Tone::OnAccent
            } else {
                Tone::Tertiary
            }))
    }
}

/// One-of-n choice with icons (e.g. theme: system / light / dark).
#[derive(IntoElement)]
pub struct Segmented {
    id: ElementId,
    options: Vec<(IconName, SharedString, bool, OnClick)>,
}

impl Segmented {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            options: Vec::new(),
        }
    }
    pub fn option(
        mut self,
        icon: IconName,
        tooltip: impl Into<SharedString>,
        selected: bool,
        f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.options
            .push((icon, tooltip.into(), selected, Box::new(f)));
        self
    }
}

impl RenderOnce for Segmented {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::colors(cx);
        let id = self.id;
        h_flex()
            .id(id.clone())
            .p(px(2.))
            .gap(px(2.))
            .rounded(radius::MD)
            .border_1()
            .border_color(c.border)
            .children(
                self.options
                    .into_iter()
                    .enumerate()
                    .map(|(i, (icon, tip, selected, f))| {
                        div()
                            .id(ElementId::NamedInteger(
                                format!("{id}-opt").into(),
                                i as u64,
                            ))
                            .w(px(layout::CONTROL))
                            .h(px(layout::KBD + 4.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(radius::SM)
                            .cursor_pointer()
                            .map(|el| {
                                if selected {
                                    el.bg(c.selected)
                                } else {
                                    el.hover(move |s| s.bg(c.canvas_hover))
                                }
                            })
                            .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                            .on_click(f)
                            .child(Icon::new(icon).small().tone(if selected {
                                Tone::Accent
                            } else {
                                Tone::Icon
                            }))
                    }),
            )
    }
}

/// Opens search: looks like a search field (filled pill, magnifier, hint, shortcut) so it
/// reads as "search" at a glance, but is a button — typing happens in the palette.
#[derive(IntoElement)]
pub struct SearchField {
    id: ElementId,
    placeholder: SharedString,
    keys: Option<SharedString>,
    on_click: Option<OnClick>,
}

impl SearchField {
    pub fn new(id: impl Into<ElementId>, placeholder: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            placeholder: placeholder.into(),
            keys: None,
            on_click: None,
        }
    }
    pub fn kbd(mut self, keys: impl Into<SharedString>) -> Self {
        self.keys = Some(keys.into());
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl RenderOnce for SearchField {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::colors(cx);
        h_flex()
            .id(self.id)
            .w(px(layout::SEARCH))
            .h(px(layout::BUTTON))
            .pl(px(layout::GAP))
            .pr(px(layout::TIGHT + 2.))
            .gap(px(layout::STACK))
            .rounded_full()
            .bg(c.hover)
            .cursor_text()
            .hover(move |s| s.bg(c.selected))
            .child(Icon::new(IconName::Search).small())
            .child(
                div().flex_1().min_w_0().child(
                    Label::callout(self.placeholder)
                        .tone(Tone::Tertiary)
                        .truncate(),
                ),
            )
            .children(self.keys.map(Kbd::new))
            .when_some(self.on_click, |el, f| el.on_click(f))
    }
}
