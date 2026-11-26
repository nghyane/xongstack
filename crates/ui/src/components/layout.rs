use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::{prelude::FluentBuilder as _, *};

use super::{Glyph, Label, OnClick, Tone};
use crate::IconName;
use crate::theme::{
    FONT_FAMILY, Palette, Surface as _, backdrop, eid, frame, layout,
    motion::{self, Curve, Speed},
    radius,
};
use crate::tokens::surface::STROKE_WIDTH;

/// The app window: black page with the reference's faint sheen, a sidebar, a centred
/// content column and an optional overlay (toast) pinned to the bottom.
#[derive(IntoElement)]
pub struct Page {
    sidebar: Option<AnyElement>,
    content: Vec<AnyElement>,
    overlay: Option<AnyElement>,
    compact: bool,
}

impl Page {
    pub fn new() -> Self {
        Self {
            sidebar: None,
            content: Vec::new(),
            overlay: None,
            compact: false,
        }
    }
    pub fn sidebar(mut self, el: impl IntoElement) -> Self {
        self.sidebar = Some(el.into_any_element());
        self
    }
    pub fn child(mut self, el: impl IntoElement) -> Self {
        self.content.push(el.into_any_element());
        self
    }
    pub fn overlay(mut self, el: Option<impl IntoElement>) -> Self {
        self.overlay = el.map(|e| e.into_any_element());
        self
    }
    /// Narrow window: smaller side padding.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
}

impl Default for Page {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Page {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = Palette::get();
        h_flex()
            .size_full()
            .font_family(FONT_FAMILY)
            .bg(p.background)
            .text_color(p.text_primary)
            .children(self.sidebar)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .h_full()
                    .min_w_0()
                    .child(backdrop(&p))
                    .child(
                        div()
                            .id("page-scroll")
                            .size_full()
                            .overflow_y_scroll()
                            .child(
                                v_flex()
                                    .w_full()
                                    .max_w(px(layout::CONTENT_MAX))
                                    .mx_auto()
                                    .px(px(if self.compact {
                                        layout::PAGE_SIDE_COMPACT
                                    } else {
                                        layout::PAGE_SIDE
                                    }))
                                    .pt(px(layout::PAGE_TOP))
                                    .pb(px(layout::PAGE_BOTTOM))
                                    .gap(px(layout::SECTION))
                                    .children(self.content),
                            ),
                    )
                    .when_some(self.overlay, |el, overlay| {
                        el.child(
                            h_flex()
                                .absolute()
                                .left_0()
                                .right_0()
                                .bottom(px(layout::SECTION))
                                .justify_center()
                                .child(overlay),
                        )
                    }),
            )
    }
}

/// Wordmark like the reference ("Easy" cream + "Comix" accent), serif.
#[derive(IntoElement)]
pub struct Brand {
    first: SharedString,
    second: SharedString,
    compact: bool,
}

impl Brand {
    pub fn new(first: impl Into<SharedString>, second: impl Into<SharedString>) -> Self {
        Self {
            first: first.into(),
            second: second.into(),
            compact: false,
        }
    }
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
}

impl RenderOnce for Brand {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let initial: SharedString = self
            .first
            .chars()
            .next()
            .map(|c| c.to_string())
            .unwrap_or_default()
            .into();
        h_flex()
            .when(self.compact, |el| {
                el.child(Label::brand(initial).tone(Tone::Accent))
            })
            .when(!self.compact, |el| {
                el.child(Label::brand(format!("{}\u{00A0}", self.first)))
                    .child(Label::brand(self.second).tone(Tone::Accent))
            })
    }
}

/// Left navigation column: brand, a label, items, footer note. Separated from the
/// content by a 1pt hairline.
#[derive(IntoElement)]
pub struct Sidebar {
    brand: Brand,
    label: Option<SharedString>,
    items: Vec<NavItem>,
    footer: Option<SharedString>,
    compact: bool,
}

impl Sidebar {
    pub fn new(brand: Brand) -> Self {
        Self {
            brand,
            label: None,
            items: Vec::new(),
            footer: None,
            compact: false,
        }
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    pub fn items(mut self, items: impl IntoIterator<Item = NavItem>) -> Self {
        self.items.extend(items);
        self
    }
    pub fn footer(mut self, text: impl Into<SharedString>) -> Self {
        self.footer = Some(text.into());
        self
    }
    /// Icon-only rail (narrow windows).
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
}

impl RenderOnce for Sidebar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = Palette::get();
        let compact = self.compact;
        v_flex()
            .w(px(if compact {
                layout::SIDEBAR_COMPACT
            } else {
                layout::SIDEBAR
            }))
            .h_full()
            .flex_shrink_0()
            .bg(p.background)
            .hairline_right(&p)
            // Sidebar keyline = SIDEBAR_INSET (column padding) + SIDEBAR_INSET (inside a
            // nav chip): brand, label, icons and footer all start there. The first line
            // shares the page's top keyline.
            .px(px(layout::SIDEBAR_INSET))
            .when(compact, |el| el.items_center())
            .pt(px(layout::PAGE_TOP))
            .pb(px(layout::INSET))
            .gap(px(layout::NAV_GAP))
            .child(
                div()
                    .when(!compact, |el| el.pl(px(layout::SIDEBAR_INSET)))
                    .pb(px(layout::SECTION))
                    .child(self.brand.compact(compact)),
            )
            .when_some(self.label.filter(|_| !compact), |el, label| {
                el.child(
                    div()
                        .pl(px(layout::SIDEBAR_INSET))
                        .pb(px(layout::STACK))
                        .child(Label::overline(label).tone(Tone::Tertiary)),
                )
            })
            .children(self.items.into_iter().map(|i| i.compact(compact)))
            .child(div().flex_1())
            .when_some(self.footer.filter(|_| !compact), |el, text| {
                el.child(
                    div()
                        .pl(px(layout::SIDEBAR_INSET))
                        .child(Label::caption(text).tone(Tone::Tertiary)),
                )
            })
    }
}

/// One navigation entry. Selected = surface fill + hairline (a ghost chip on a
/// surface, as in the reference); others are text.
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
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = Palette::get();
        let label = self.label.clone();
        let count = self.count;
        h_flex()
            .id(self.id)
            .h(px(layout::BUTTON))
            .rounded(radius::CHIP)
            .map(|el| {
                if self.compact {
                    el.w(px(layout::SIDEBAR_COMPACT - 2. * layout::SIDEBAR_INSET))
                        .justify_center()
                } else {
                    // The 1pt border is inside the chip: subtract it so content sits on
                    // the sidebar keyline.
                    el.px(px(layout::SIDEBAR_INSET - STROKE_WIDTH))
                        .gap(px(layout::GAP))
                }
            })
            .cursor_pointer()
            .border_1()
            .map(|el| {
                if self.selected {
                    el.bg(p.raised_fill).border_color(p.hairline)
                } else {
                    el.border_color(transparent_black())
                        .hover(move |s| s.bg(p.hover))
                }
            })
            .child(Glyph::new(self.icon).tone(if self.selected {
                Tone::Primary
            } else {
                Tone::Control
            }))
            .when(!self.compact, |el| {
                el.child(div().flex_1().child(Label::secondary(self.label).tone(
                    if self.selected {
                        Tone::Primary
                    } else {
                        Tone::Secondary
                    },
                )))
                .when_some(count, |el, n| el.child(Label::caption(n.to_string())))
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

/// Page title block: overline (date), serif title, subtitle, optional aside (progress).
/// Stacks vertically when `compact`.
#[derive(IntoElement)]
pub struct PageHeader {
    overline: SharedString,
    title: SharedString,
    subtitle: SharedString,
    aside: Option<AnyElement>,
    compact: bool,
}

impl PageHeader {
    pub fn new(
        overline: impl Into<SharedString>,
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
    ) -> Self {
        Self {
            overline: overline.into(),
            title: title.into(),
            subtitle: subtitle.into(),
            aside: None,
            compact: false,
        }
    }
    pub fn aside(mut self, el: impl IntoElement) -> Self {
        self.aside = Some(el.into_any_element());
        self
    }
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
}

impl RenderOnce for PageHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let title = v_flex()
            .gap(px(layout::TIGHT))
            .child(Label::display(self.title))
            .child(Label::secondary(self.subtitle));
        v_flex()
            .gap(px(layout::STACK))
            .child(Label::overline(self.overline))
            .map(|el| {
                if self.compact {
                    el.gap(px(layout::GAP)).child(title).children(self.aside)
                } else {
                    el.child(
                        h_flex()
                            .items_end()
                            .justify_between()
                            .gap(px(layout::SECTION))
                            .child(title)
                            .children(self.aside),
                    )
                }
            })
    }
}

/// A raised surface: flat fill + one 1pt gradient stroke. `focused` turns the stroke
/// `control` (keyboard focus). Children are laid out vertically and clipped.
#[derive(IntoElement)]
pub struct Card {
    children: Vec<AnyElement>,
    focused: bool,
    crossfade: u64,
}

impl Card {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            focused: false,
            crossfade: 0,
        }
    }
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }
    pub fn child(mut self, el: impl IntoElement) -> Self {
        self.children.push(el.into_any_element());
        self
    }
    pub fn children(mut self, els: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(els.into_iter().map(|e| e.into_any_element()));
        self
    }
    /// Fade the content in when `generation` changes (e.g. filter switch); 0 = never.
    pub fn crossfade(mut self, generation: u64) -> Self {
        self.crossfade = generation;
        self
    }
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Card {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = Palette::get();
        let content = v_flex().children(self.children);
        let content = match self.crossfade {
            0 => content.into_any_element(),
            g => content
                .with_animation(
                    eid("crossfade", g, 0),
                    motion::animation(Speed::Fast, Curve::Standard),
                    |el, d| el.opacity(d),
                )
                .into_any_element(),
        };
        frame(&p, radius::CARD, self.focused.then_some(p.control)).child(
            v_flex()
                .raised_fill(&p, radius::CARD)
                .overflow_hidden()
                .child(content),
        )
    }
}
