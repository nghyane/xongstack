//! Todo list screen (spec: spec/screens/todo-list.md, tokens: design/tokens.json).
//!
//! Data flow is the same on every platform:
//! - `items` mirrors the core list (snapshot + diffs from `TodoStore::subscribe`),
//! - user actions call store methods,
//! - the UI re-renders from the diff stream; it never mutates `items` itself.

use std::sync::Arc;

use app_core::{Todo, TodoStore, Vector};
use chrono::{Datelike, Local};
use futures_util::StreamExt;
use gpui_kit::assets::IconName;
use gpui_kit::component::{
    Icon, Theme, ThemeMode, h_flex,
    input::{Input, InputEvent, InputState},
    v_flex,
};
use gpui_kit::{prelude::FluentBuilder as _, *};

use crate::theme::{Appearance, FONT_FAMILY, Palette, TypeScale as _, radius};

// ---------------------------------------------------------------------------------------
// Filters (smart lists) — pure UI, see spec
// ---------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    All,
    Active,
    Important,
    Completed,
}

impl Filter {
    const ALL: [Filter; 4] = [Self::All, Self::Active, Self::Important, Self::Completed];

    fn label(self) -> &'static str {
        match self {
            Self::All => "Tất cả",
            Self::Active => "Đang làm",
            Self::Important => "Quan trọng",
            Self::Completed => "Đã xong",
        }
    }

    fn icon(self) -> IconName {
        match self {
            Self::All => IconName::Inbox,
            Self::Active => IconName::Circle,
            Self::Important => IconName::Star,
            Self::Completed => IconName::CircleCheck,
        }
    }

    fn matches(self, t: &Todo) -> bool {
        match self {
            Self::All => true,
            Self::Active => !t.done,
            Self::Important => t.important,
            Self::Completed => t.done,
        }
    }

    fn empty_copy(self) -> (&'static str, &'static str, IconName) {
        match self {
            Self::All => (
                "Chưa có công việc nào",
                "Thêm việc đầu tiên ở ô phía trên.",
                IconName::Sparkles,
            ),
            Self::Active => (
                "Không còn việc nào",
                "Bạn đã hoàn thành tất cả. Tuyệt vời!",
                IconName::CircleCheck,
            ),
            Self::Important => (
                "Chưa có việc quan trọng",
                "Gắn sao cho một việc để thấy nó ở đây.",
                IconName::Star,
            ),
            Self::Completed => (
                "Chưa xong việc nào",
                "Tick vào vòng tròn khi bạn làm xong.",
                IconName::ListTodo,
            ),
        }
    }
}

// ---------------------------------------------------------------------------------------
// Screen
// ---------------------------------------------------------------------------------------

pub struct TodoScreen {
    store: Arc<TodoStore>,
    /// Mirror of the core list, kept in sync by `_updates`.
    items: Vector<Todo>,
    filter: Filter,
    appearance: Appearance,
    input: Entity<InputState>,
    error: Option<SharedString>,
    _updates: Task<()>,
    _subscriptions: Vec<Subscription>,
}

impl TodoScreen {
    pub fn new(store: Arc<TodoStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Thêm một việc cần làm…"));
        let subscriptions = vec![
            cx.subscribe_in(&input, window, |this, _, event, window, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    this.add(window, cx);
                }
            }),
        ];

        // Snapshot + diff stream, taken atomically by the core.
        let (items, mut stream) = store.subscribe();
        let updates = cx.spawn(async move |this, cx| {
            while let Some(batch) = stream.next().await {
                let alive = this.update(cx, |this, cx| {
                    for diff in batch {
                        diff.apply(&mut this.items);
                    }
                    cx.notify();
                });
                if alive.is_err() {
                    break; // screen was closed
                }
            }
        });

        let this = Self {
            store,
            items,
            filter: Filter::All,
            appearance: Appearance::Light,
            input,
            error: None,
            _updates: updates,
            _subscriptions: subscriptions,
        };
        this.apply_component_theme(window, cx);
        this
    }

    // -- actions -------------------------------------------------------------------------

    fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.input.read(cx).value();
        match self.store.add(&title) {
            Ok(_) => {
                self.error = None;
                self.input
                    .update(cx, |input, cx| input.set_value("", window, cx));
                if matches!(self.filter, Filter::Completed | Filter::Important) {
                    self.filter = Filter::All; // make the new item visible
                }
            }
            Err(err) => self.error = Some(localize_error(&err).into()),
        }
        cx.notify();
    }

    fn toggle_appearance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.appearance = match self.appearance {
            Appearance::Light => Appearance::Dark,
            Appearance::Dark => Appearance::Light,
        };
        self.apply_component_theme(window, cx);
        cx.notify();
    }

    /// Keeps gpui-component widgets (the text input) in sync with our tokens.
    fn apply_component_theme(&self, window: &mut Window, cx: &mut App) {
        let mode = match self.appearance {
            Appearance::Light => ThemeMode::Light,
            Appearance::Dark => ThemeMode::Dark,
        };
        Theme::change(mode, Some(window), cx);
        let p = Palette::for_appearance(self.appearance);
        let theme = Theme::global_mut(cx);
        theme.font_family = FONT_FAMILY.into();
        theme.font_size = px(15.);
        theme.foreground = p.text_primary;
        theme.muted_foreground = p.text_tertiary;
        theme.caret = p.accent;
        theme.selection = p.accent.opacity(0.25);
        window.refresh();
    }

    fn count(&self, filter: Filter) -> usize {
        self.items.iter().filter(|t| filter.matches(t)).count()
    }

    // -- views ---------------------------------------------------------------------------

    fn render_sidebar(&self, p: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let nav = Filter::ALL.into_iter().map(|f| {
            let selected = f == self.filter;
            h_flex()
                .id(SharedString::from(format!("nav-{f:?}")))
                .h(px(36.))
                .px_2p5()
                .gap_2p5()
                .rounded(radius::MD)
                .cursor_pointer()
                .t_callout()
                .when(selected, |el| el.bg(p.accent_soft).text_color(p.accent))
                .when(!selected, |el| {
                    el.text_color(p.text_secondary)
                        .hover(move |s| s.bg(p.surface_hover).text_color(p.text_primary))
                })
                .child(Icon::new(f.icon()).size(px(16.)))
                .child(div().flex_1().child(f.label()))
                .child(
                    div()
                        .t_caption()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if selected { p.accent } else { p.text_tertiary })
                        .child(self.count(f).to_string()),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.filter = f;
                    cx.notify();
                }))
        });

        let (mode_icon, mode_label) = match self.appearance {
            Appearance::Light => (IconName::Moon, "Giao diện tối"),
            Appearance::Dark => (IconName::Sun, "Giao diện sáng"),
        };

        v_flex()
            .w(px(248.))
            .h_full()
            .flex_shrink_0()
            .bg(p.sidebar)
            .border_r_1()
            .border_color(p.border)
            .px_3()
            .py_4()
            .gap_1()
            // Brand
            .child(
                h_flex()
                    .gap_2p5()
                    .px_2()
                    .pb_5()
                    .child(
                        div()
                            .size(px(28.))
                            .rounded(px(8.))
                            .bg(p.accent)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                Icon::new(IconName::Check)
                                    .size(px(16.))
                                    .text_color(p.on_accent),
                            ),
                    )
                    .child(div().t_title().child("Việc cần làm")),
            )
            .child(
                div()
                    .px_2()
                    .pb_1()
                    .t_overline()
                    .text_color(p.text_tertiary)
                    .child("DANH SÁCH"),
            )
            .children(nav)
            .child(div().flex_1())
            .child(
                h_flex()
                    .id("appearance")
                    .h(px(36.))
                    .px_2p5()
                    .gap_2p5()
                    .rounded(radius::MD)
                    .cursor_pointer()
                    .t_callout()
                    .text_color(p.text_secondary)
                    .hover(move |s| s.bg(p.surface_hover).text_color(p.text_primary))
                    .child(Icon::new(mode_icon).size(px(16.)))
                    .child(mode_label)
                    .on_click(
                        cx.listener(|this, _, window, cx| this.toggle_appearance(window, cx)),
                    ),
            )
            .child(
                div()
                    .px_2p5()
                    .pt_2()
                    .t_caption()
                    .text_color(p.text_tertiary)
                    .child(format!("Rust core v{} · GPUI", env!("CARGO_PKG_VERSION"))),
            )
    }

    fn render_header(&self, p: Palette) -> impl IntoElement {
        let total = self.items.len();
        let done = self.count(Filter::Completed);
        let remaining = total - done;
        let pct = if total == 0 {
            0.
        } else {
            done as f32 / total as f32
        };

        v_flex()
            .gap_1()
            .child(
                div()
                    .t_overline()
                    .text_color(p.text_tertiary)
                    .child(vietnamese_date()),
            )
            .child(
                h_flex()
                    .items_end()
                    .justify_between()
                    .gap_6()
                    .child(
                        v_flex()
                            .gap_1()
                            .child(div().t_display().child(self.filter.label()))
                            .child(
                                div()
                                    .t_callout()
                                    .font_weight(FontWeight::NORMAL)
                                    .text_color(p.text_secondary)
                                    .child(format!("{remaining} việc còn lại · {done} đã xong")),
                            ),
                    )
                    .child(
                        v_flex()
                            .w(px(200.))
                            .gap_2()
                            .pb_1()
                            .child(
                                h_flex()
                                    .justify_between()
                                    .t_caption()
                                    .text_color(p.text_secondary)
                                    .child("Tiến độ")
                                    .child(
                                        div()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(p.text_primary)
                                            .child(format!("{:.0}%", pct * 100.)),
                                    ),
                            )
                            .child(div().h(px(6.)).w_full().rounded_full().bg(p.border).child(
                                div().h_full().rounded_full().bg(p.accent).w(relative(pct)),
                            )),
                    ),
            )
    }

    fn render_composer(&self, p: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap_2()
            .child(
                h_flex()
                    .h(px(56.))
                    .pl_4()
                    .pr_2()
                    .gap_3()
                    .bg(p.surface)
                    .border_1()
                    .border_color(if self.error.is_some() {
                        p.danger
                    } else {
                        p.border
                    })
                    .rounded(radius::LG)
                    .shadow_xs()
                    .child(Icon::new(IconName::Plus).size(px(18.)).text_color(p.accent))
                    .child(
                        div()
                            .flex_1()
                            .child(Input::new(&self.input).appearance(false)),
                    )
                    .child(
                        h_flex()
                            .id("add")
                            .h(px(36.))
                            .px_3p5()
                            .gap_2()
                            .rounded(radius::MD)
                            .bg(p.accent)
                            .hover(move |s| s.bg(p.accent_hover))
                            .cursor_pointer()
                            .text_color(p.on_accent)
                            .t_callout()
                            .child("Thêm")
                            .child(
                                div()
                                    .px_1()
                                    .rounded(px(4.))
                                    .bg(white().opacity(0.18))
                                    .t_caption()
                                    .child("↵"),
                            )
                            .on_click(cx.listener(|this, _, window, cx| this.add(window, cx))),
                    ),
            )
            .when_some(self.error.clone(), |el, err| {
                el.child(div().px_1().t_caption().text_color(p.danger).child(err))
            })
    }

    fn render_row(&self, todo: &Todo, first: bool, p: Palette) -> impl IntoElement {
        let id = todo.id;
        let (toggle, star, remove) = (self.store.clone(), self.store.clone(), self.store.clone());

        let checkbox = div()
            .id(SharedString::from(format!("check-{id}")))
            .size(px(20.))
            .flex_shrink_0()
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .when(todo.done, |el| {
                el.bg(p.success).child(
                    Icon::new(IconName::Check)
                        .size(px(13.))
                        .text_color(p.on_accent),
                )
            })
            .when(!todo.done, |el| {
                el.border_2()
                    .border_color(p.border_strong)
                    .hover(move |s| s.border_color(p.accent))
            })
            .on_click(move |_, _, _| {
                let _ = toggle.toggle(id); // the diff stream re-renders us
            });

        let icon_button = |name: &str, icon: IconName, color: Hsla, hover: Hsla, always: bool| {
            div()
                .id(SharedString::from(format!("{name}-{id}")))
                .size(px(30.))
                .flex_shrink_0()
                .rounded(radius::SM)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_color(color)
                .when(!always, |el| {
                    el.opacity(0.).group_hover("row", |s| s.opacity(1.))
                })
                .hover(move |s| s.bg(p.background).text_color(hover))
                .child(Icon::new(icon).size(px(16.)))
        };

        h_flex()
            .id(SharedString::from(format!("row-{id}")))
            .group("row")
            .h(px(52.))
            .pl_4()
            .pr_2()
            .gap_3()
            .when(!first, |el| el.border_t_1().border_color(p.border))
            .hover(move |s| s.bg(p.surface_hover))
            .child(checkbox)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .t_body()
                    .when(todo.done, |el| {
                        el.line_through().text_color(p.text_tertiary)
                    })
                    .child(todo.title.clone()),
            )
            .child(
                icon_button(
                    "star",
                    IconName::Star,
                    if todo.important {
                        p.star
                    } else {
                        p.text_tertiary
                    },
                    p.star,
                    todo.important,
                )
                .on_click(move |_, _, _| {
                    let _ = star.toggle_important(id);
                }),
            )
            .child(
                icon_button("remove", IconName::Trash, p.text_tertiary, p.danger, false).on_click(
                    move |_, _, _| {
                        let _ = remove.remove(id);
                    },
                ),
            )
    }

    fn render_list(&self, p: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let visible: Vec<&Todo> = self
            .items
            .iter()
            .filter(|t| self.filter.matches(t))
            .collect();
        let has_done = self.count(Filter::Completed) > 0;
        let (empty_title, empty_body, empty_icon) = self.filter.empty_copy();
        let clear_store = self.store.clone();
        let sample_store = self.store.clone();

        let text_button = |id: &'static str, label: &'static str, hover: Hsla| {
            div()
                .id(id)
                .px_2()
                .py_1()
                .rounded(radius::SM)
                .cursor_pointer()
                .t_callout()
                .text_color(p.text_secondary)
                .hover(move |s| s.bg(p.surface_hover).text_color(hover))
                .child(label)
        };

        v_flex()
            .bg(p.surface)
            .border_1()
            .border_color(p.border)
            .rounded(radius::LG)
            .shadow_xs()
            .overflow_hidden()
            .when(visible.is_empty(), |el| {
                el.child(
                    v_flex()
                        .items_center()
                        .py_16()
                        .gap_3()
                        .child(
                            div()
                                .size(px(48.))
                                .rounded_full()
                                .bg(p.accent_soft)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(Icon::new(empty_icon).size(px(22.)).text_color(p.accent)),
                        )
                        .child(div().pt_1().t_title().child(empty_title))
                        .child(
                            div()
                                .t_callout()
                                .font_weight(FontWeight::NORMAL)
                                .text_color(p.text_secondary)
                                .child(empty_body),
                        ),
                )
            })
            .children(
                visible
                    .iter()
                    .enumerate()
                    .map(|(i, t)| self.render_row(t, i == 0, p)),
            )
            .child(
                h_flex()
                    .h(px(44.))
                    .pl_4()
                    .pr_2()
                    .justify_between()
                    .border_t_1()
                    .border_color(p.border)
                    .bg(p.background.opacity(0.5))
                    .child(
                        div()
                            .t_caption()
                            .text_color(p.text_tertiary)
                            .child(format!("{} công việc", visible.len())),
                    )
                    .child(
                        h_flex()
                            .gap_1()
                            .child(text_button("samples", "Thêm việc mẫu", p.accent).on_click(
                                cx.listener(move |this, _, _, cx| {
                                    for title in SAMPLE_TASKS {
                                        let _ = sample_store.add(title);
                                    }
                                    this.filter = Filter::All;
                                    cx.notify();
                                }),
                            ))
                            .when(has_done, |el| {
                                el.child(
                                    text_button("clear", "Xoá việc đã xong", p.danger).on_click(
                                        move |_, _, _| {
                                            clear_store.clear_completed();
                                        },
                                    ),
                                )
                            }),
                    ),
            )
    }
}

impl Render for TodoScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::for_appearance(self.appearance);

        h_flex()
            .size_full()
            .font_family(FONT_FAMILY)
            .bg(p.background)
            .text_color(p.text_primary)
            .child(self.render_sidebar(p, cx))
            .child(
                div()
                    .id("content")
                    .flex_1()
                    .h_full()
                    .overflow_y_scroll()
                    .child(
                        v_flex()
                            .w_full()
                            .max_w(px(760.))
                            .mx_auto()
                            .px_10()
                            .pt_10()
                            .pb_16()
                            .gap_6()
                            .child(self.render_header(p))
                            .child(self.render_composer(p, cx))
                            .child(self.render_list(p, cx)),
                    ),
            )
    }
}

// ---------------------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------------------

const SAMPLE_TASKS: [&str; 4] = [
    "Thiết kế màn hình đăng nhập",
    "Viết test cho TodoStore",
    "Đóng gói XCFramework cho iOS",
    "Gửi bản build thử nghiệm cho đội",
];

fn localize_error(err: &app_core::TodoError) -> String {
    match err {
        app_core::TodoError::EmptyTitle => "Hãy nhập nội dung công việc.".into(),
        app_core::TodoError::TitleTooLong { max } => {
            format!("Nội dung quá dài (tối đa {max} ký tự).")
        }
        app_core::TodoError::NotFound(_) => "Công việc này không còn tồn tại.".into(),
    }
}

fn vietnamese_date() -> String {
    const WEEKDAYS: [&str; 7] = [
        "THỨ HAI",
        "THỨ BA",
        "THỨ TƯ",
        "THỨ NĂM",
        "THỨ SÁU",
        "THỨ BẢY",
        "CHỦ NHẬT",
    ];
    let now = Local::now();
    format!(
        "{}, {} THÁNG {}",
        WEEKDAYS[now.weekday().num_days_from_monday() as usize],
        now.day(),
        now.month()
    )
}
