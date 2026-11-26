//! Todo list screen (spec: spec/screens/todo-list.md, tokens: design/tokens.json).
//!
//! Data flow is the same on every platform:
//! - `items` mirrors the core list (snapshot + diffs from `TodoStore::subscribe`),
//! - user actions call store methods,
//! - the UI re-renders from the diff stream; it never mutates `items` itself.
//!
//! Motion: diffs are inspected *before* they are applied to decide what animates
//! (row enter, checkbox, star, progress). Exits are animated by the UI first and only
//! then committed to the core, because a removed row no longer exists to animate.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use app_core::{Removal, Todo, TodoId, TodoStore, Vector, VectorDiff};
use chrono::{Datelike, Local};
use futures_util::StreamExt;
use gpui_kit::assets::IconName;
use gpui_kit::component::{
    Icon, Theme, ThemeMode, h_flex,
    input::{Input, InputEvent, InputState},
    tooltip::Tooltip,
    v_flex,
};
use gpui_kit::{prelude::FluentBuilder as _, *};

use crate::theme::{
    Appearance, FONT_FAMILY, Palette, STAR_FILLED, Surface as _, TypeScale as _, backdrop, frame,
    hairline_divider, mix,
    motion::{self, Curve, Speed},
    radius,
};

actions!(
    todo,
    [
        SelectNext,
        SelectPrev,
        ToggleSelected,
        StarSelected,
        DeleteSelected,
        FocusComposer,
        FocusList,
        Undo
    ]
);

/// Keyboard map. Bindings in "TodoList" only fire while the list (not the text field)
/// has focus, so typing "s" or space in the composer is never intercepted.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("down", SelectNext, Some("TodoList")),
        KeyBinding::new("j", SelectNext, Some("TodoList")),
        KeyBinding::new("up", SelectPrev, Some("TodoList")),
        KeyBinding::new("k", SelectPrev, Some("TodoList")),
        KeyBinding::new("space", ToggleSelected, Some("TodoList")),
        KeyBinding::new("enter", ToggleSelected, Some("TodoList")),
        KeyBinding::new("s", StarSelected, Some("TodoList")),
        KeyBinding::new("delete", DeleteSelected, Some("TodoList")),
        KeyBinding::new("backspace", DeleteSelected, Some("TodoList")),
        KeyBinding::new("n", FocusComposer, Some("TodoList")),
        KeyBinding::new("secondary-n", FocusComposer, Some("TodoScreen")),
        // Inside the text field, the Input's own ctrl/cmd-z (text undo) wins: deeper context.
        KeyBinding::new("secondary-z", Undo, Some("TodoScreen")),
        KeyBinding::new("escape", FocusList, Some("TodoComposer > Input")),
        KeyBinding::new("down", FocusList, Some("TodoComposer > Input")),
    ]);
}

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

    /// Lists that show finished items in a collapsible group at the bottom.
    fn groups_completed(self) -> bool {
        matches!(self, Self::All | Self::Important)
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
// Motion bookkeeping
// ---------------------------------------------------------------------------------------

/// What changed on a row, and a generation so the same animation can replay.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RowMotion {
    Enter(u64),
    Done(u64),
    Star(u64),
}

struct Toast {
    id: u64,
    message: SharedString,
    removal: Option<Removal>,
}

/// Progress bar tween: from → to, replayed when `gen` changes.
#[derive(Clone, Copy)]
struct ProgressTween {
    from: f32,
    to: f32,
    generation: u64,
}

fn eid(prefix: &str, a: u64, b: u64) -> ElementId {
    SharedString::from(format!("{prefix}-{a}-{b}")).into()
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

    list_focus: FocusHandle,
    selected: Option<TodoId>,
    hovered: Option<TodoId>,
    /// "focus-visible": focus ring and selection bar only after keyboard use,
    /// not after a mouse click.
    keyboard_nav: bool,
    show_completed: bool,

    motion: HashMap<TodoId, RowMotion>,
    leaving: HashSet<TodoId>,
    /// Just-completed rows stay in place briefly so the user sees the checkbox
    /// animation before the row moves into the "Đã xong" group.
    settling: HashSet<TodoId>,
    progress: ProgressTween,
    filter_gen: u64,
    toast: Option<Toast>,
    next_generation: u64,

    _toast_timer: Option<Task<()>>,
    _updates: Task<()>,
    _subscriptions: Vec<Subscription>,
}

impl TodoScreen {
    pub fn new(store: Arc<TodoStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Thêm một việc cần làm…"));
        let subscriptions = vec![
            cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
                InputEvent::PressEnter { .. } => this.add(window, cx),
                // Typing clears a stale validation error and re-evaluates the Add button.
                InputEvent::Change => {
                    this.error = None;
                    cx.notify();
                }
                InputEvent::Focus | InputEvent::Blur => cx.notify(),
            }),
        ];

        // Snapshot + diff stream, taken atomically by the core.
        let (items, mut stream) = store.subscribe();
        let updates = cx.spawn(async move |this, cx| {
            while let Some(batch) = stream.next().await {
                let alive = this.update(cx, |this, cx| {
                    this.apply_batch(batch, cx);
                    cx.notify();
                });
                if alive.is_err() {
                    break; // screen was closed
                }
            }
        });

        let initial_progress = progress_of(&items);
        let this = Self {
            store,
            items,
            filter: Filter::All,
            appearance: Appearance::Light,
            input,
            error: None,
            list_focus: cx.focus_handle(),
            selected: None,
            hovered: None,
            keyboard_nav: false,
            show_completed: true,
            motion: HashMap::new(),
            leaving: HashSet::new(),
            settling: HashSet::new(),
            progress: ProgressTween {
                from: initial_progress,
                to: initial_progress,
                generation: 0,
            },
            filter_gen: 0,
            toast: None,
            next_generation: 0,
            _toast_timer: None,
            _updates: updates,
            _subscriptions: subscriptions,
        };
        this.apply_component_theme(window, cx);
        this
    }

    fn bump(&mut self) -> u64 {
        self.next_generation += 1;
        self.next_generation
    }

    /// Applies a batch of core diffs, recording which rows should animate.
    fn apply_batch(&mut self, batch: Vec<VectorDiff<Todo>>, cx: &mut Context<Self>) {
        let before = progress_of(&self.items);
        for diff in batch {
            match &diff {
                VectorDiff::PushBack { value }
                | VectorDiff::PushFront { value }
                | VectorDiff::Insert { value, .. } => {
                    let g = self.bump();
                    self.motion.insert(value.id, RowMotion::Enter(g));
                }
                VectorDiff::Append { values } => {
                    for v in values {
                        let g = self.bump();
                        self.motion.insert(v.id, RowMotion::Enter(g));
                    }
                }
                VectorDiff::Set { index, value } => {
                    if let Some((old_done, old_important)) =
                        self.items.get(*index).map(|o| (o.done, o.important))
                    {
                        let g = self.bump();
                        if old_done != value.done {
                            self.motion.insert(value.id, RowMotion::Done(g));
                            if value.done && self.filter.groups_completed() {
                                self.settle(value.id, cx);
                            }
                        } else if !old_important && value.important {
                            self.motion.insert(value.id, RowMotion::Star(g));
                        }
                    }
                }
                _ => {}
            }
            diff.apply(&mut self.items);
        }

        // Forget state for rows that are gone.
        let present: HashSet<TodoId> = self.items.iter().map(|t| t.id).collect();
        self.motion.retain(|id, _| present.contains(id));
        self.leaving.retain(|id| present.contains(id));
        self.settling.retain(|id| present.contains(id));
        if self.hovered.is_some_and(|id| !present.contains(&id)) {
            self.hovered = None;
        }

        let after = progress_of(&self.items);
        if (after - before).abs() > f32::EPSILON {
            let generation = self.bump();
            self.progress = ProgressTween {
                from: before,
                to: after,
                generation,
            };
        }
    }

    fn settle(&mut self, id: TodoId, cx: &mut Context<Self>) {
        self.settling.insert(id);
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(motion::duration(Speed::Slow) * 2)
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.settling.remove(&id) {
                    // Arrives in the completed group with an enter animation.
                    let g = this.bump();
                    this.motion.insert(id, RowMotion::Enter(g));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    // -- actions -------------------------------------------------------------------------

    fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.input.read(cx).value();
        match self.store.add(&title) {
            Ok(todo) => {
                self.error = None;
                self.input
                    .update(cx, |input, cx| input.set_value("", window, cx));
                if !self.filter.matches(&todo) {
                    self.set_filter(Filter::All);
                }
            }
            Err(err) => self.error = Some(localize_error(&err).into()),
        }
        cx.notify();
    }

    fn set_filter(&mut self, filter: Filter) {
        if self.filter != filter {
            self.filter = filter;
            self.filter_gen = self.bump();
            self.selected = None;
        }
    }

    /// Animates the rows out, then commits the removal and offers Undo.
    fn delete(&mut self, target: DeleteTarget, cx: &mut Context<Self>) {
        let ids: Vec<TodoId> = match target {
            DeleteTarget::One(id) => vec![id],
            DeleteTarget::Completed => self.items.iter().filter(|t| t.done).map(|t| t.id).collect(),
        };
        if ids.is_empty() || ids.iter().any(|id| self.leaving.contains(id)) {
            return;
        }
        if let Some(sel) = self.selected
            && ids.contains(&sel)
        {
            self.selected = self.neighbor_of(sel);
        }
        self.leaving.extend(ids.iter().copied());
        cx.notify();

        let store = self.store.clone();
        cx.spawn(async move |this, cx| {
            // Commit one frame after the exit animation ends, never before.
            cx.background_executor()
                .timer(motion::duration(Speed::Base) + std::time::Duration::from_millis(32))
                .await;
            let _ = this.update(cx, |this, cx| {
                let (removal, message) = match target {
                    DeleteTarget::One(id) => match store.remove(id) {
                        Ok(r) => {
                            let title = r
                                .todos()
                                .next()
                                .map(|t| t.title.clone())
                                .unwrap_or_default();
                            let msg = format!("Đã xoá “{}”", ellipsize(&title, 32));
                            (r, msg)
                        }
                        Err(_) => return,
                    },
                    DeleteTarget::Completed => {
                        let r = store.clear_completed();
                        let msg = format!("Đã xoá {} việc đã xong", r.len());
                        (r, msg)
                    }
                };
                this.show_toast(message.into(), Some(removal), cx);
            });
        })
        .detach();
    }

    fn undo(&mut self, cx: &mut Context<Self>) {
        if let Some(toast) = self.toast.take()
            && let Some(removal) = toast.removal
        {
            self.store.restore(removal); // rows come back through the diff stream (Insert → enter animation)
        }
        cx.notify();
    }

    fn show_toast(
        &mut self,
        message: SharedString,
        removal: Option<Removal>,
        cx: &mut Context<Self>,
    ) {
        let id = self.bump();
        self.toast = Some(Toast {
            id,
            message,
            removal,
        });
        self._toast_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(5))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.toast.as_ref().is_some_and(|t| t.id == id) {
                    this.toast = None;
                    cx.notify();
                }
            });
        }));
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

    /// Keeps gpui-component widgets (the text input, tooltips) in sync with our tokens.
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

    // -- keyboard ------------------------------------------------------------------------

    /// Rows the keyboard can move through, in display order.
    fn navigable_ids(&self) -> Vec<TodoId> {
        let (active, done) = self.visible_partition();
        let mut ids: Vec<TodoId> = active.iter().map(|t| t.id).collect();
        if !self.filter.groups_completed() || self.show_completed {
            ids.extend(done.iter().map(|t| t.id));
        }
        ids
    }

    fn neighbor_of(&self, id: TodoId) -> Option<TodoId> {
        let ids = self.navigable_ids();
        let pos = ids.iter().position(|x| *x == id)?;
        ids.get(pos + 1)
            .or_else(|| pos.checked_sub(1).and_then(|p| ids.get(p)))
            .copied()
    }

    fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        self.keyboard_nav = true;
        let ids = self.navigable_ids();
        if ids.is_empty() {
            return;
        }
        let next = match self.selected.and_then(|s| ids.iter().position(|x| *x == s)) {
            Some(pos) => (pos as isize + delta).clamp(0, ids.len() as isize - 1) as usize,
            None if delta >= 0 => 0,
            None => ids.len() - 1,
        };
        self.selected = Some(ids[next]);
        cx.notify();
    }

    fn focus_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.keyboard_nav = true;
        window.focus(&self.list_focus, cx);
        if self.selected.is_none() {
            self.selected = self.navigable_ids().first().copied();
        }
        cx.notify();
    }

    // -- data for rendering ----------------------------------------------------------------

    /// Visible items split into (open, finished) for the current filter.
    fn visible_partition(&self) -> (Vec<Todo>, Vec<Todo>) {
        let visible = self
            .items
            .iter()
            .filter(|t| self.filter.matches(t))
            .cloned();
        if self.filter.groups_completed() {
            visible.partition(|t| !t.done || self.settling.contains(&t.id))
        } else {
            (visible.collect(), Vec::new())
        }
    }

    fn count(&self, filter: Filter) -> usize {
        self.items.iter().filter(|t| filter.matches(t)).count()
    }
}

#[derive(Clone, Copy)]
enum DeleteTarget {
    One(TodoId),
    Completed,
}

// ---------------------------------------------------------------------------------------
// Views
// ---------------------------------------------------------------------------------------

impl TodoScreen {
    fn render_sidebar(
        &self,
        p: Palette,
        compact: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let nav = Filter::ALL.into_iter().map(|f| {
            let selected = f == self.filter;
            let count = self.count(f);
            h_flex()
                .id(SharedString::from(format!("nav-{f:?}")))
                .h(px(36.))
                .when(compact, |el| el.w(px(40.)).justify_center())
                .when(!compact, |el| el.px_2p5().gap_2p5())
                .rounded(radius::MD)
                .cursor_pointer()
                .t_callout()
                .when(selected, |el| {
                    el.bg(p.raised_fill).ghost(&p).text_color(p.accent)
                })
                .when(!selected, |el| {
                    el.text_color(p.text_secondary)
                        .hover(move |s| s.bg(p.surface_hover).text_color(p.text_primary))
                })
                .child(Icon::new(f.icon()).size(px(16.)))
                .when(!compact, |el| {
                    el.child(div().flex_1().child(f.label())).child(
                        div()
                            .t_caption()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if selected { p.accent } else { p.text_tertiary })
                            .child(count.to_string()),
                    )
                })
                .when(compact, |el| {
                    let label = format!("{} · {count}", f.label());
                    el.tooltip(move |window, cx| Tooltip::new(label.clone()).build(window, cx))
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.set_filter(f);
                    cx.notify();
                }))
        });

        let (mode_icon, mode_label) = match self.appearance {
            Appearance::Light => (IconName::Moon, "Giao diện tối"),
            Appearance::Dark => (IconName::Sun, "Giao diện sáng"),
        };

        v_flex()
            .w(px(if compact { 64. } else { 248. }))
            .h_full()
            .flex_shrink_0()
            .relative()
            .bg(p.sidebar)
            .hairline_right(&p)
            .when(compact, |el| el.items_center().px_3())
            .when(!compact, |el| el.px_3())
            .py_4()
            .gap_1()
            .child(
                h_flex()
                    .gap_2p5()
                    .when(!compact, |el| el.px_2())
                    .pb_5()
                    .child(
                        div()
                            .size(px(28.))
                            .rounded(px(8.))
                            .primary(&p)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                Icon::new(IconName::Check)
                                    .size(px(16.))
                                    .text_color(p.on_accent),
                            ),
                    )
                    .when(!compact, |el| {
                        el.child(div().t_brand().child("Việc cần làm"))
                    }),
            )
            .when(!compact, |el| {
                el.child(
                    div()
                        .px_2()
                        .pb_1()
                        .t_overline()
                        .text_color(p.text_tertiary)
                        .child("DANH SÁCH"),
                )
            })
            .children(nav)
            .child(div().flex_1())
            .child(
                h_flex()
                    .id("appearance")
                    .h(px(36.))
                    .when(compact, |el| el.w(px(40.)).justify_center())
                    .when(!compact, |el| el.px_2p5().gap_2p5())
                    .rounded(radius::MD)
                    .cursor_pointer()
                    .t_callout()
                    .text_color(p.text_secondary)
                    .hover(move |s| s.bg(p.surface_hover).text_color(p.text_primary))
                    .child(Icon::new(mode_icon).size(px(16.)))
                    .when(!compact, |el| el.child(mode_label))
                    .when(compact, |el| {
                        el.tooltip(move |window, cx| Tooltip::new(mode_label).build(window, cx))
                    })
                    .on_click(
                        cx.listener(|this, _, window, cx| this.toggle_appearance(window, cx)),
                    ),
            )
            .when(!compact, |el| {
                el.child(
                    div()
                        .px_2p5()
                        .pt_2()
                        .t_caption()
                        .text_color(p.text_tertiary)
                        .child(format!("Rust core v{} · GPUI", env!("CARGO_PKG_VERSION"))),
                )
            })
    }

    fn render_header(&self, p: Palette, compact: bool) -> impl IntoElement {
        let total = self.items.len();
        let done = self.count(Filter::Completed);
        let remaining = total - done;
        let tween = self.progress;

        let bar_fill = div().h_full().rounded_full().bg(p.accent);
        let bar_fill = if tween.generation == 0 || motion::reduced() {
            bar_fill.w(relative(tween.to)).into_any_element()
        } else {
            bar_fill
                .with_animation(
                    eid("progress", tween.generation, 0),
                    motion::animation(Speed::Slow, Curve::Standard),
                    move |el, d| el.w(relative(tween.from + (tween.to - tween.from) * d)),
                )
                .into_any_element()
        };

        let progress = v_flex()
            .when(compact, |el| el.w_full())
            .when(!compact, |el| el.w(px(200.)))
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
                            .child(format!("{:.0}%", tween.to * 100.)),
                    ),
            )
            .child(
                div()
                    .h(px(6.))
                    .w_full()
                    .rounded_full()
                    .bg(p.hairline)
                    .child(bar_fill),
            );

        let title = v_flex()
            .gap_1()
            .child(div().t_display().child(self.filter.label()))
            .child(
                div()
                    .t_callout()
                    .font_weight(FontWeight::NORMAL)
                    .text_color(p.text_secondary)
                    .child(format!("{remaining} việc còn lại · {done} đã xong")),
            );

        v_flex()
            .gap_1()
            .child(
                div()
                    .t_overline()
                    .text_color(p.text_tertiary)
                    .child(vietnamese_date()),
            )
            .map(|el| {
                if compact {
                    el.gap_3().child(title).child(progress)
                } else {
                    el.child(
                        h_flex()
                            .items_end()
                            .justify_between()
                            .gap_6()
                            .child(title)
                            .child(progress),
                    )
                }
            })
    }

    fn render_composer(
        &self,
        p: Palette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let focused = self.input.read(cx).focus_handle(cx).is_focused(window);
        let empty = self.input.read(cx).value().trim().is_empty();
        let border = if self.error.is_some() {
            p.danger
        } else if focused {
            p.accent
        } else {
            p.border
        };

        v_flex()
            .gap_2()
            .child(
                frame(
                    &p,
                    px(28.),
                    (focused || self.error.is_some()).then_some(border),
                )
                .child(
                    h_flex()
                        .key_context("TodoComposer")
                        .on_action(cx.listener(|this, _: &FocusList, window, cx| {
                            this.focus_list(window, cx)
                        }))
                        .h(px(54.))
                        .pl_5()
                        .pr_1p5()
                        .gap_3()
                        .raised_fill(&p, px(28.))
                        .child(Icon::new(IconName::Plus).size(px(18.)).text_color(p.accent))
                        .child(
                            div()
                                .flex_1()
                                .child(Input::new(&self.input).appearance(false)),
                        )
                        .child(
                            h_flex()
                                .id("add")
                                .h(px(42.))
                                .px_4()
                                .gap_2()
                                .rounded_full()
                                .t_callout()
                                // Disabled = same shape as a ghost (hairline, muted label), no fill.
                                .when(empty, |el| el.primary_disabled(&p).cursor_default())
                                .when(!empty, |el| {
                                    el.primary(&p)
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(p.accent_hover))
                                        .on_click(
                                            cx.listener(|this, _, window, cx| this.add(window, cx)),
                                        )
                                })
                                .child("Thêm")
                                .child(
                                    div()
                                        .px_1()
                                        .rounded(px(4.))
                                        .when(!empty, |el| el.bg(white().opacity(0.18)))
                                        .when(empty, |el| el.ghost(&p))
                                        .t_caption()
                                        .child("↵"),
                                ),
                        ),
                ),
            )
            .when_some(self.error.clone(), |el, err| {
                el.child(
                    div()
                        .px_1()
                        .t_caption()
                        .text_color(p.danger)
                        .child(err)
                        .with_animation(
                            "error",
                            motion::animation(Speed::Fast, Curve::Decelerate),
                            |el, d| el.opacity(d),
                        ),
                )
            })
    }

    fn render_row(
        &self,
        todo: &Todo,
        first: bool,
        list_focused: bool,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = todo.id;
        let hovered = self.hovered == Some(id);
        let selected = list_focused && self.selected == Some(id);
        let row_motion = self.motion.get(&id).copied();
        let leaving = self.leaving.contains(&id);
        let (toggle, star) = (self.store.clone(), self.store.clone());

        // Checkbox ------------------------------------------------------------------
        let checkbox = div()
            .id(SharedString::from(format!("check-{id}")))
            .size(px(20.))
            .flex_shrink_0()
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                let _ = toggle.toggle(id); // the diff stream re-renders us
            });
        let checkbox = if todo.done {
            let check = Icon::new(IconName::Check)
                .size(px(13.))
                .text_color(p.on_success);
            match row_motion {
                Some(RowMotion::Done(g)) => checkbox
                    .child(check.with_animation(
                        eid("check-icon", id, g),
                        motion::animation(Speed::Base, Curve::Spring),
                        |icon, d| icon.size(px(13. * motion::scale(0.4, d))),
                    ))
                    .with_animation(
                        eid("check-fill", id, g),
                        motion::animation(Speed::Base, Curve::Standard),
                        move |el, d| el.bg(mix(p.surface, p.success, d)),
                    )
                    .into_any_element(),
                _ => checkbox.bg(p.success).child(check).into_any_element(),
            }
        } else {
            // Ghost ring like the reference controls; 2px borderStrong to meet 3:1.
            checkbox
                .border_2()
                .border_color(p.border_strong)
                .hover(move |s| s.border_color(p.accent)) // edge-ok: checkbox ring (3:1), hover affordance
                .into_any_element()
        };

        // Title ---------------------------------------------------------------------
        let title = div()
            .flex_1()
            .min_w_0()
            .truncate()
            .t_body()
            .when(todo.done, |el| el.line_through())
            .child(todo.title.clone());
        let title = match (todo.done, row_motion) {
            (true, Some(RowMotion::Done(g))) => title
                .with_animation(
                    eid("title", id, g),
                    motion::animation(Speed::Base, Curve::Standard),
                    move |el, d| el.text_color(mix(p.text_primary, p.text_tertiary, d)),
                )
                .into_any_element(),
            (true, _) => title.text_color(p.text_tertiary).into_any_element(),
            (false, _) => title.text_color(p.text_primary).into_any_element(),
        };

        // Actions: only rendered when they can be seen (no invisible click targets) ---
        let show_star = todo.important || hovered || selected;
        let show_delete = hovered || selected;
        let icon_button = |name: &str, hover: Hsla| {
            div()
                .id(SharedString::from(format!("{name}-{id}")))
                .size(px(30.))
                .flex_shrink_0()
                .rounded(radius::SM)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(p.background).text_color(hover))
        };
        let star_icon = if todo.important {
            let icon = Icon::default()
                .path(STAR_FILLED)
                .size(px(16.))
                .text_color(p.star);
            match row_motion {
                Some(RowMotion::Star(g)) => icon
                    .with_animation(
                        eid("star", id, g),
                        motion::animation(Speed::Base, Curve::Spring),
                        |i, d| i.size(px(16. * motion::scale(0.5, d))),
                    )
                    .into_any_element(),
                _ => icon.into_any_element(),
            }
        } else {
            Icon::new(IconName::Star)
                .size(px(16.))
                .text_color(p.text_tertiary)
                .into_any_element()
        };
        let star_label = if todo.important {
            "Bỏ gắn sao (S)"
        } else {
            "Gắn sao (S)"
        };
        let star_button = icon_button("star", p.star)
            .tooltip(move |window, cx| Tooltip::new(star_label).build(window, cx))
            .child(star_icon)
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                let _ = star.toggle_important(id);
            });
        let delete_button = icon_button("remove", p.danger)
            .text_color(p.text_tertiary)
            .tooltip(|window, cx| Tooltip::new("Xoá (Delete)").build(window, cx))
            .child(Icon::new(IconName::Trash).size(px(16.)))
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.delete(DeleteTarget::One(id), cx);
            }));

        // Row -----------------------------------------------------------------------
        let row = h_flex()
            .id(SharedString::from(format!("row-{id}")))
            .relative()
            .h(px(52.))
            .flex_shrink_0()
            .overflow_hidden()
            .pl_4()
            .pr_2()
            .gap_3()
            .when(selected, |el| el.bg(p.accent_soft.opacity(0.6)))
            .when(!selected, |el| el.hover(move |s| s.bg(p.surface_hover)))
            .when(selected, |el| {
                // Keyboard focus indicator: accent bar on the leading edge.
                el.child(
                    div()
                        .absolute()
                        .left_0()
                        .top_2()
                        .bottom_2()
                        .w(px(3.))
                        .rounded_r(px(2.))
                        .bg(p.accent),
                )
            })
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                if *hovered {
                    this.hovered = Some(id);
                } else if this.hovered == Some(id) {
                    this.hovered = None;
                }
                cx.notify();
            }))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.selected = Some(id);
                this.keyboard_nav = false;
                window.focus(&this.list_focus, cx);
                cx.notify();
            }))
            .child(checkbox)
            .child(title)
            .when(show_star, |el| el.child(star_button))
            .when(show_delete, |el| el.child(delete_button))
            // Keep the trailing edge stable when actions are hidden.
            .when(!show_star, |el| {
                el.child(div().size(px(30.)).flex_shrink_0())
            })
            .when(!show_delete, |el| {
                el.child(div().size(px(30.)).flex_shrink_0())
            });

        // The etched divider belongs to the row, inset to the text column (16 + 20 + 12),
        // so it enters and leaves together with the row.
        let row_h = if first { 52. } else { 54. };
        let row = v_flex()
            .relative()
            .flex_shrink_0()
            .overflow_hidden()
            .when(!first, |el| el.child(hairline_divider(&p, px(48.))))
            .child(row);

        if leaving {
            return row
                .with_animation(
                    eid("leave", id, 0),
                    // Standard (not accelerate): an accelerate curve "waits" then pops,
                    // and the row turned invisible before its height collapsed.
                    motion::animation(Speed::Base, Curve::Standard),
                    // Fade out in the first half, collapse height over the whole duration.
                    move |el, d| el.opacity((1. - d * 2.).max(0.)).h(px(row_h * (1. - d))),
                )
                .into_any_element();
        }
        match row_motion {
            Some(RowMotion::Enter(g)) => row
                .with_animation(
                    eid("enter", id, g),
                    motion::animation(Speed::Slow, Curve::Decelerate),
                    |el, d| el.opacity(d).top(px(motion::travel(8., d))),
                )
                .into_any_element(),
            _ => row.into_any_element(),
        }
    }

    fn render_list(&self, p: Palette, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (active, done) = self.visible_partition();
        let list_focused = self.list_focus.is_focused(window) && self.keyboard_nav;
        let grouped = self.filter.groups_completed() && !done.is_empty();
        let is_empty = active.is_empty() && done.is_empty();
        let (empty_title, empty_body, empty_icon) = self.filter.empty_copy();
        let has_done = self.count(Filter::Completed) > 0;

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

        let mut rows: Vec<AnyElement> = Vec::new();
        for (i, t) in active.iter().enumerate() {
            rows.push(self.render_row(t, i == 0, list_focused, p, cx));
        }
        if grouped {
            let open = self.show_completed;
            rows.push(
                v_flex()
                    .when(!active.is_empty(), |el| {
                        el.child(hairline_divider(&p, px(16.)))
                    })
                    .child(
                        h_flex()
                            .id("completed-group")
                            .h(px(40.))
                            .px_4()
                            .gap_2()
                            .cursor_pointer()
                            .t_overline()
                            .text_color(p.text_tertiary)
                            .hover(move |s| s.text_color(p.text_secondary))
                            .child(
                                Icon::new(if open {
                                    IconName::ChevronDown
                                } else {
                                    IconName::ChevronRight
                                })
                                .size(px(14.)),
                            )
                            .child(format!("ĐÃ XONG · {}", done.len()))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.show_completed = !this.show_completed;
                                cx.notify();
                            })),
                    )
                    .into_any_element(),
            );
        }
        if !grouped || self.show_completed {
            for (i, t) in done.iter().enumerate() {
                rows.push(self.render_row(
                    t,
                    i == 0 && !grouped && active.is_empty(),
                    list_focused,
                    p,
                    cx,
                ));
            }
        }

        let body = v_flex().children(rows);
        let body = if self.filter_gen == 0 {
            body.into_any_element()
        } else {
            body.with_animation(
                eid("filter", self.filter_gen, 0),
                motion::animation(Speed::Fast, Curve::Standard),
                |el, d| el.opacity(d),
            )
            .into_any_element()
        };

        frame(&p, radius::LG, list_focused.then_some(p.accent)).child(
            v_flex()
                .id("todo-list")
                .track_focus(&self.list_focus)
                .key_context("TodoList")
                // Any pointer use inside the list hides the keyboard focus ring again.
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        if this.keyboard_nav {
                            this.keyboard_nav = false;
                            cx.notify();
                        }
                    }),
                )
                .on_action(cx.listener(|this, _: &SelectNext, _, cx| this.move_selection(1, cx)))
                .on_action(cx.listener(|this, _: &SelectPrev, _, cx| this.move_selection(-1, cx)))
                .on_action(cx.listener(|this, _: &ToggleSelected, _, _| {
                    if let Some(id) = this.selected {
                        let _ = this.store.toggle(id);
                    }
                }))
                .on_action(cx.listener(|this, _: &StarSelected, _, _| {
                    if let Some(id) = this.selected {
                        let _ = this.store.toggle_important(id);
                    }
                }))
                .on_action(cx.listener(|this, _: &DeleteSelected, _, cx| {
                    if let Some(id) = this.selected {
                        this.delete(DeleteTarget::One(id), cx);
                    }
                }))
                .raised_fill(&p, radius::LG)
                .overflow_hidden()
                .when(is_empty, |el| {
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
                                    .child(
                                        Icon::new(empty_icon).size(px(22.)).text_color(p.accent),
                                    ),
                            )
                            .child(div().pt_1().t_title().child(empty_title))
                            .child(
                                div()
                                    .t_callout()
                                    .font_weight(FontWeight::NORMAL)
                                    .text_color(p.text_secondary)
                                    .child(empty_body),
                            )
                            .with_animation(
                                eid("empty", self.filter_gen, self.items.len() as u64),
                                motion::animation(Speed::Slow, Curve::Decelerate),
                                |el, d| el.opacity(d).top(px(motion::travel(6., d))),
                            ),
                    )
                })
                .child(body)
                .child(hairline_divider(&p, px(16.)))
                .child(
                    h_flex()
                        .h(px(44.))
                        .pl_4()
                        .pr_2()
                        .justify_between()
                        .child(
                            div()
                                .t_caption()
                                .text_color(p.text_tertiary)
                                .child(format!("{} công việc", active.len() + done.len())),
                        )
                        .child(
                            h_flex()
                                .gap_1()
                                // Developer affordance: hidden in release builds.
                                .when(cfg!(debug_assertions), |el| {
                                    let store = self.store.clone();
                                    el.child(
                                        text_button("samples", "Thêm việc mẫu", p.accent).on_click(
                                            cx.listener(move |this, _, _, cx| {
                                                for title in SAMPLE_TASKS {
                                                    let _ = store.add(title);
                                                }
                                                this.set_filter(Filter::All);
                                                cx.notify();
                                            }),
                                        ),
                                    )
                                })
                                .when(has_done, |el| {
                                    el.child(
                                        text_button("clear", "Xoá việc đã xong", p.danger)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.delete(DeleteTarget::Completed, cx)
                                            })),
                                    )
                                }),
                        ),
                ),
        )
    }

    fn render_toast(&self, p: Palette, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let toast = self.toast.as_ref()?;
        let inner = h_flex()
            .gap_4()
            .pl_4()
            .pr_1p5()
            .py_1p5()
            .raised_fill(&p, radius::MD)
            .text_color(p.text_primary)
            .t_callout()
            .child(toast.message.clone())
            .when(toast.removal.is_some(), |el| {
                el.child(
                    h_flex()
                        .id("undo")
                        .gap_2()
                        .px_2p5()
                        .py_1p5()
                        .rounded(radius::SM)
                        .cursor_pointer()
                        .text_color(p.accent)
                        .hover(move |s| s.bg(p.surface_hover))
                        .child(Icon::new(IconName::Undo2).size(px(14.)))
                        .child("Hoàn tác")
                        .child(div().t_caption().opacity(0.7).child("Ctrl Z"))
                        .on_click(cx.listener(|this, _, _, cx| this.undo(cx))),
                )
            });
        let card = frame(&p, radius::MD, None)
            .relative()
            .child(inner)
            .with_animation(
                eid("toast", toast.id, 0),
                motion::animation(Speed::Base, Curve::Decelerate),
                |el, d| el.opacity(d).top(px(motion::travel(12., d))),
            );
        Some(
            h_flex()
                .absolute()
                .left_0()
                .right_0()
                .bottom(px(24.))
                .justify_center()
                .child(card),
        )
    }
}

impl Render for TodoScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::for_appearance(self.appearance);
        let width = window.viewport_size().width;
        let compact_sidebar = width < px(900.);
        let compact_header = width < px(760.);

        h_flex()
            .key_context("TodoScreen")
            .on_action(cx.listener(|this, _: &FocusComposer, window, cx| {
                this.input.update(cx, |input, cx| input.focus(window, cx));
            }))
            .on_action(cx.listener(|this, _: &Undo, _, cx| this.undo(cx)))
            .size_full()
            .font_family(FONT_FAMILY)
            .bg(p.background)
            .text_color(p.text_primary)
            .child(self.render_sidebar(p, compact_sidebar, cx))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .h_full()
                    .min_w_0()
                    .child(backdrop(&p))
                    .child(
                        div().id("content").size_full().overflow_y_scroll().child(
                            v_flex()
                                .w_full()
                                .max_w(px(760.))
                                .mx_auto()
                                .when(compact_sidebar, |el| el.px_6())
                                .when(!compact_sidebar, |el| el.px_10())
                                .pt_10()
                                .pb_24()
                                .gap_6()
                                .child(self.render_header(p, compact_header))
                                .child(self.render_composer(p, window, cx))
                                .child(self.render_list(p, window, cx)),
                        ),
                    )
                    .children(self.render_toast(p, cx)),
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

fn progress_of(items: &Vector<Todo>) -> f32 {
    if items.is_empty() {
        0.
    } else {
        items.iter().filter(|t| t.done).count() as f32 / items.len() as f32
    }
}

fn ellipsize(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_owned()
    } else {
        format!("{}…", s.chars().take(max - 1).collect::<String>())
    }
}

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
