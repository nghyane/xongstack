use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{prelude::FluentBuilder as _, *};

use super::{Icon, Label, OnClick, Tone};
use crate::IconName;
use crate::theme::{FONT_FAMILY, Theme, layout, line, radius};

/// The window. Default: one centred column on one surface — toolbar, header, content —
/// with a toast layer and a modal layer (with scrim). With `sidebar` (many lists): the
/// sidebar on the canvas and the column on a raised panel.
#[derive(IntoElement, Default)]
pub struct AppShell {
    sidebar: Option<AnyElement>,
    toolbar: Option<(AnyElement, AnyElement)>,
    header: Option<AnyElement>,
    body: Vec<AnyElement>,
    toast: Option<AnyElement>,
    modal: Option<(AnyElement, OnClick)>,
    compact: bool,
}

impl AppShell {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn sidebar(mut self, el: impl IntoElement) -> Self {
        self.sidebar = Some(el.into_any_element());
        self
    }
    pub fn header(mut self, el: impl IntoElement) -> Self {
        self.header = Some(el.into_any_element());
        self
    }
    pub fn child(mut self, el: impl IntoElement) -> Self {
        self.body.push(el.into_any_element());
        self
    }
    pub fn toast(mut self, el: Option<impl IntoElement>) -> Self {
        self.toast = el.map(IntoElement::into_any_element);
        self
    }
    /// Top bar on the content column: `leading` (brand) left, `trailing` (actions) right.
    pub fn toolbar(mut self, leading: impl IntoElement, trailing: impl IntoElement) -> Self {
        self.toolbar = Some((leading.into_any_element(), trailing.into_any_element()));
        self
    }
    /// Shown centred near the top over a scrim (command palette, dialogs). A click on the
    /// scrim calls `on_dismiss`.
    pub fn modal(
        mut self,
        el: Option<impl IntoElement>,
        on_dismiss: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.modal = el.map(|el| (el.into_any_element(), Box::new(on_dismiss) as OnClick));
        self
    }
    /// Narrow window: smaller side padding.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
}

impl RenderOnce for AppShell {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let c = theme.colors;
        let pad = if self.compact {
            layout::CONTENT_PAD_COMPACT
        } else {
            layout::CONTENT_PAD
        };
        let column = || {
            div()
                .w_full()
                .max_w(px(layout::CONTENT_MAX + 2. * pad))
                .mx_auto()
                .px(px(pad))
        };

        let content = div()
            .id("content-scroll")
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .child(
                column().child(
                    v_flex()
                        .pt(px(layout::PAGE_TOP))
                        .pb(px(layout::HEADER_TOP * 2.))
                        .gap(px(layout::SECTION_GAP))
                        .children(self.header)
                        .children(self.body),
                ),
            );
        let toolbar = self.toolbar.map(|(leading, trailing)| {
            div().h(px(layout::TOOLBAR)).flex_shrink_0().w_full().child(
                column().h_full().child(
                    h_flex()
                        .h_full()
                        .justify_between()
                        .child(leading)
                        // Actions end where row actions end.
                        .child(
                            h_flex()
                                .pr(px(layout::ROW_PAD))
                                .gap(px(layout::TIGHT))
                                .child(trailing),
                        ),
                ),
            )
        });
        let toast = self.toast.map(|toast| {
            h_flex()
                .absolute()
                .left_0()
                .right_0()
                .bottom(px(layout::DOCK_BOTTOM))
                .justify_center()
                .child(toast)
        });

        // One column on one surface; with a sidebar, the column sits on a raised panel.
        let main = match self.sidebar {
            None => div()
                .size_full()
                .bg(c.surface)
                .child(
                    v_flex()
                        .size_full()
                        .relative()
                        .children(toolbar)
                        .child(content)
                        .children(toast),
                )
                .into_any_element(),
            Some(sidebar) => h_flex()
                .size_full()
                .bg(c.canvas)
                .child(sidebar)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .pt(px(layout::WINDOW_GAP))
                        .pr(px(layout::WINDOW_GAP))
                        .pb(px(layout::WINDOW_GAP))
                        .child(
                            v_flex()
                                .size_full()
                                .relative()
                                .bg(c.surface)
                                .rounded(radius::LG)
                                .shadow(theme.panel_shadow())
                                .overflow_hidden()
                                .children(toolbar)
                                .child(content)
                                .children(toast),
                        ),
                )
                .into_any_element(),
        };

        div()
            .size_full()
            .relative()
            .font_family(FONT_FAMILY)
            .text_color(c.text)
            .child(main)
            .when_some(self.modal, |el, (modal, dismiss)| {
                el.child(
                    div()
                        .id("modal-scrim")
                        .absolute()
                        .inset_0()
                        .bg(c.scrim)
                        .flex()
                        .flex_col()
                        .items_center()
                        .pt(px(layout::PALETTE_TOP))
                        .on_click(dismiss)
                        // Clicks inside the modal never reach the scrim.
                        .child(
                            div()
                                .id("modal")
                                .on_click(|_, _, cx| cx.stop_propagation())
                                .child(modal),
                        ),
                )
            })
    }
}

/// The wordmark "xong" (text only) at the start of the toolbar or sidebar.
#[derive(IntoElement)]
pub struct AppBrand {
    name: SharedString,
    compact: bool,
}

impl AppBrand {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            compact: false,
        }
    }
    fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
}

impl RenderOnce for AppBrand {
    /// Wordmark only. The done dot is NOT used here: inside the app a circle with a check
    /// always means "this task is done" (one shape, one meaning).
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let name = if self.compact {
            self.name.chars().take(1).collect::<String>().into()
        } else {
            self.name
        };
        h_flex()
            .h(px(layout::NAV_ROW))
            .when(!self.compact, |el| el.pl(px(layout::ROW_PAD)))
            .when(self.compact, |el| el.justify_center())
            .child(Label::headline(name))
    }
}

/// The "done dot": a filled circle with a check — the completed checkbox. It means
/// "done", so it appears only where that is the meaning: the app icon and the "everything
/// is done" celebration. Default follows the theme (`done` / `on_done`); `identity()` is
/// the fixed lime of the app icon.
#[derive(IntoElement)]
pub struct BrandMark {
    size: f32,
    identity: bool,
}

impl BrandMark {
    pub fn new(size: f32) -> Self {
        Self {
            size,
            identity: false,
        }
    }
    pub fn identity(mut self) -> Self {
        self.identity = true;
        self
    }
}

impl RenderOnce for BrandMark {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::colors(cx);
        let (fill, ink) = if self.identity {
            (c.brand, c.on_brand)
        } else {
            (c.done, c.on_done)
        };
        // Small marks need the heavier checkbox stroke to read; large ones the standard.
        let glyph = if self.size < 32. {
            IconName::CheckBold
        } else {
            IconName::Check
        };
        div()
            .size(px(self.size))
            .flex_shrink_0()
            .rounded_full()
            .bg(fill)
            .flex()
            .items_center()
            .justify_center()
            .child(
                gpui_kit::component::Icon::default()
                    .path(glyph.path())
                    .size(px(self.size * 0.6))
                    .text_color(ink),
            )
    }
}

/// Left navigation on the window canvas.
#[derive(IntoElement)]
pub struct Sidebar {
    brand: AppBrand,
    search: Option<AnyElement>,
    label: Option<SharedString>,
    items: Vec<NavItem>,
    footer: Option<AnyElement>,
    compact: bool,
}

impl Sidebar {
    pub fn new(brand: AppBrand) -> Self {
        Self {
            brand,
            search: None,
            label: None,
            items: Vec::new(),
            footer: None,
            compact: false,
        }
    }
    pub fn search(mut self, el: impl IntoElement) -> Self {
        self.search = Some(el.into_any_element());
        self
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    pub fn items(mut self, items: impl IntoIterator<Item = NavItem>) -> Self {
        self.items.extend(items);
        self
    }
    pub fn footer(mut self, el: impl IntoElement) -> Self {
        self.footer = Some(el.into_any_element());
        self
    }
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
}

impl RenderOnce for Sidebar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let compact = self.compact;
        v_flex()
            .w(px(if compact {
                layout::SIDEBAR_COMPACT
            } else {
                layout::SIDEBAR
            }))
            .h_full()
            .flex_shrink_0()
            .px(px(layout::SIDEBAR_PAD))
            .pt(px(layout::WINDOW_GAP + layout::TIGHT))
            .pb(px(layout::SIDEBAR_PAD))
            .when(compact, |el| el.items_center())
            .child(self.brand.compact(compact))
            .when_some(self.search, |el, s| {
                el.child(div().w_full().mt(px(layout::STACK)).child(s))
            })
            .when_some(self.label.filter(|_| !compact), |el, label| {
                el.child(
                    div()
                        .mt(px(layout::SECTION_GAP))
                        .mb(px(layout::TIGHT))
                        .pl(px(layout::ROW_PAD))
                        .child(Label::caption_strong(label)),
                )
            })
            .when(compact, |el| el.mt(px(layout::SECTION_GAP)))
            .child(
                v_flex()
                    .w_full()
                    .gap(px(2.))
                    .children(self.items.into_iter().map(|i| i.compact(compact))),
            )
            .child(div().flex_1())
            .children(self.footer)
    }
}

/// One navigation entry: list icon in its colour, label, count. Selected = a raised chip.
#[derive(IntoElement)]
pub struct NavItem {
    id: ElementId,
    icon: IconName,
    label: SharedString,
    count: Option<usize>,
    selected: bool,
    compact: bool,
    on_click: Option<OnClick>,
}

impl NavItem {
    pub fn new(id: impl Into<ElementId>, icon: IconName, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon,
            label: label.into(),
            count: None,
            selected: false,
            compact: false,
            on_click: None,
        }
    }
    pub fn count(mut self, n: usize) -> Self {
        self.count = Some(n);
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl RenderOnce for NavItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::colors(cx);
        let icon = Icon::new(self.icon).tone(if self.selected {
            Tone::Primary
        } else {
            Tone::Icon
        });
        let label = self.label.clone();
        let count = self.count;
        let base = if self.compact {
            h_flex()
                .h(px(layout::NAV_ROW))
                .w(px(layout::SIDEBAR_COMPACT - 2. * layout::SIDEBAR_PAD))
                .justify_center()
                .child(icon)
        } else {
            line(layout::NAV_ROW, Some(icon.into_any_element()))
                .w_full()
                .child(div().flex_1().child(if self.selected {
                    Label::callout_strong(self.label)
                } else {
                    Label::callout(self.label).tone(Tone::Secondary)
                }))
                .when_some(count, |el, n| {
                    el.child(Label::caption(n.to_string()).tone(Tone::Tertiary))
                })
        };
        base.id(self.id)
            .rounded(radius::MD)
            .cursor_pointer()
            .map(|el| {
                if self.selected {
                    el.bg(c.selected)
                } else {
                    el.hover(move |s| s.bg(c.canvas_hover))
                }
            })
            .when(self.compact, |el| {
                let tip: SharedString = match count {
                    Some(n) => format!("{label} · {n}").into(),
                    None => label,
                };
                el.tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
            })
            .when_some(self.on_click, |el, f| el.on_click(f))
    }
}

/// List title, then a meta line: an optional indicator (progress ring) and the subtitle.
/// Starts on the checkbox column so the page reads as one column.
#[derive(IntoElement)]
pub struct PageHeader {
    title: SharedString,
    subtitle: SharedString,
    meta: Option<AnyElement>,
}

impl PageHeader {
    pub fn new(title: impl Into<SharedString>, subtitle: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            subtitle: subtitle.into(),
            meta: None,
        }
    }
    /// Small indicator before the subtitle (e.g. `ProgressRing`).
    pub fn meta(mut self, el: Option<impl IntoElement>) -> Self {
        self.meta = el.map(IntoElement::into_any_element);
        self
    }
}

impl RenderOnce for PageHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        v_flex()
            .px(px(layout::ROW_PAD))
            .gap(px(layout::STACK))
            .child(Label::display(self.title))
            .child(
                h_flex()
                    .gap(px(layout::STACK))
                    .children(self.meta)
                    .child(Label::callout(self.subtitle).tone(Tone::Secondary)),
            )
    }
}

/// Filter chip ("Tất cả 4"): icon, label, count. Selected = filled pill. Clicks select.
#[derive(IntoElement)]
pub struct Chip {
    id: ElementId,
    icon: IconName,
    label: SharedString,
    count: Option<usize>,
    selected: bool,
    on_click: Option<OnClick>,
}

impl Chip {
    pub fn new(id: impl Into<ElementId>, icon: IconName, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon,
            label: label.into(),
            count: None,
            selected: false,
            on_click: None,
        }
    }
    pub fn count(mut self, n: usize) -> Self {
        self.count = Some(n);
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

impl RenderOnce for Chip {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::colors(cx);
        h_flex()
            .id(self.id)
            .h(px(layout::CHIP))
            // Icon starts on the checkbox column: containers on the column edge, content
            // on ROW_PAD.
            .pl(px(layout::ROW_PAD))
            .pr(px(layout::GAP))
            .gap(px(layout::STACK - 2.))
            .rounded_full()
            .cursor_pointer()
            .map(|el| {
                if self.selected {
                    el.bg(c.selected)
                } else {
                    el.hover(move |s| s.bg(c.hover))
                }
            })
            .child(Icon::new(self.icon).tone(if self.selected {
                Tone::Primary
            } else {
                Tone::Icon
            }))
            .child(if self.selected {
                Label::callout_strong(self.label)
            } else {
                Label::callout(self.label).tone(Tone::Secondary)
            })
            // Zero is noise: a count shows only when there is something to count.
            .when_some(self.count.filter(|n| *n > 0), |el, n| {
                el.child(Label::caption(n.to_string()).tone(Tone::Tertiary))
            })
            .when_some(self.on_click, |el, f| el.on_click(f))
    }
}
