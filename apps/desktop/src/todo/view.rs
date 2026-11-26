//! Todo screen view: wires the core store, the model and the window together, and
//! composes `app_ui` components. No styling here — if something needs a new look,
//! change or add a component in `crates/ui`, never style inline.

use std::sync::Arc;

use app_core::{TodoId, TodoStore};
use chrono::NaiveDate;
use futures_util::StreamExt;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;

use app_ui::{
    Brand, Button, Card, Checkbox, ComposerField, EmptyState, FieldState, Glyph, IconButton,
    IconName, ListFooter, ListRow, NavItem, Page, PageHeader, Progress, RowAnimation,
    SectionHeader, Sidebar, Toast, motion,
};

use super::model::{DeleteTarget, Effect, Entry, Filter, RowSpec, SAMPLE_TASKS, TodoModel};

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

/// Keyboard map. "TodoList" bindings fire only while the list has focus, so typing
/// "s" or space in the composer is never intercepted.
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
        // Inside the text field the Input's own ctrl/cmd-z (text undo) wins: deeper context.
        KeyBinding::new("secondary-z", Undo, Some("TodoScreen")),
        KeyBinding::new("escape", FocusList, Some("TodoComposer > Input")),
        KeyBinding::new("down", FocusList, Some("TodoComposer > Input")),
    ]);
}

/// Breakpoints (spec: "Co giãn").
const COMPACT_SIDEBAR: f32 = 900.;
const COMPACT_HEADER: f32 = 760.;

fn filter_icon(f: Filter) -> IconName {
    match f {
        Filter::All => IconName::Inbox,
        Filter::Active => IconName::Circle,
        Filter::Important => IconName::Star,
        Filter::Completed => IconName::CircleCheck,
    }
}

fn empty_icon(f: Filter) -> IconName {
    match f {
        Filter::All => IconName::Sparkles,
        Filter::Active => IconName::CircleCheck,
        Filter::Important => IconName::Star,
        Filter::Completed => IconName::ListTodo,
    }
}

/// Where focus starts (scenarios use this).
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum InitialFocus {
    #[default]
    None,
    Composer,
    List,
}

pub struct TodoScreen {
    store: Arc<TodoStore>,
    pub model: TodoModel,
    input: Entity<InputState>,
    list_focus: FocusHandle,
    _toast_timer: Option<Task<()>>,
    _updates: Task<()>,
    _subscriptions: Vec<Subscription>,
}

impl TodoScreen {
    pub fn new(
        store: Arc<TodoStore>,
        today: NaiveDate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Thêm một việc cần làm…"));
        let subscriptions = vec![
            cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
                InputEvent::PressEnter { .. } => this.add(window, cx),
                // Typing clears a stale validation error and re-evaluates the Add button.
                InputEvent::Change => {
                    this.model.error = None;
                    cx.notify();
                }
                InputEvent::Focus | InputEvent::Blur => cx.notify(),
            }),
        ];

        // Snapshot + diff stream, taken atomically by the core.
        let (items, mut stream) = store.subscribe();
        let model = TodoModel::new(items, today);
        let updates = cx.spawn(async move |this, cx| {
            while let Some(batch) = stream.next().await {
                let alive = this.update(cx, |this, cx| {
                    let effects = this.model.apply_batch(batch);
                    this.run(effects, cx);
                    cx.notify();
                });
                if alive.is_err() {
                    break; // screen closed
                }
            }
        });

        app_ui::sync_window(window, cx);
        Self {
            store,
            model,
            input,
            list_focus: cx.focus_handle(),
            _toast_timer: None,
            _updates: updates,
            _subscriptions: subscriptions,
        }
    }

    /// Scenario hook: composer text and initial focus.
    pub fn prepare(
        &mut self,
        composer: &str,
        focus: InitialFocus,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !composer.is_empty() {
            let text = composer.to_string();
            self.input
                .update(cx, |input, cx| input.set_value(text, window, cx));
            self.model.error = None;
        }
        match focus {
            InitialFocus::None => {}
            InitialFocus::Composer => self.input.update(cx, |input, cx| input.focus(window, cx)),
            InitialFocus::List => {
                window.focus(&self.list_focus, cx);
                self.model.focus_list();
            }
        }
        if let Some(id) = self.model.toast.as_ref().map(|t| t.id) {
            self.schedule_toast_dismiss(id, cx);
        }
    }

    fn run(&mut self, effects: Vec<Effect>, cx: &mut Context<Self>) {
        for effect in effects {
            match effect {
                Effect::Settle(id) => {
                    cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(motion::settle()).await;
                        let _ = this.update(cx, |this, cx| {
                            if this.model.finish_settle(id) {
                                cx.notify();
                            }
                        });
                    })
                    .detach();
                }
            }
        }
    }

    // -- actions -------------------------------------------------------------------------

    fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.input.read(cx).value();
        if self.model.added(self.store.add(&title)) {
            self.input
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
        cx.notify();
    }

    /// Animates the rows out, then commits to the core and offers Undo.
    fn delete(&mut self, target: DeleteTarget, cx: &mut Context<Self>) {
        if !self.model.begin_delete(target) {
            return;
        }
        cx.notify();
        let store = self.store.clone();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(motion::exit_commit()).await;
            let _ = this.update(cx, |this, cx| {
                let removal = match target {
                    DeleteTarget::One(id) => match store.remove(id) {
                        Ok(r) => r,
                        Err(_) => return,
                    },
                    DeleteTarget::Completed => store.clear_completed(),
                };
                let id = this.model.deleted(removal);
                this.schedule_toast_dismiss(id, cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn schedule_toast_dismiss(&mut self, id: u64, cx: &mut Context<Self>) {
        self._toast_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(5))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.model.dismiss_toast(id) {
                    cx.notify();
                }
            });
        }));
    }

    fn undo(&mut self, cx: &mut Context<Self>) {
        if let Some(removal) = self.model.take_undo() {
            self.store.restore(removal);
        }
        cx.notify();
    }

    fn on_selected(&mut self, f: impl FnOnce(&TodoStore, TodoId)) {
        if let Some(id) = self.model.selected {
            f(&self.store, id);
        }
    }

    // -- composition -----------------------------------------------------------------------

    fn sidebar(&self, compact: bool, cx: &mut Context<Self>) -> Sidebar {
        let items = Filter::ALL.map(|f| {
            NavItem::new(
                SharedString::from(format!("nav-{f:?}")),
                filter_icon(f),
                f.label(),
            )
            .count(self.model.count(f))
            .selected(f == self.model.filter)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.model.set_filter(f);
                cx.notify();
            }))
        });
        Sidebar::new(Brand::new("Việc", "cần làm"))
            .label("Danh sách")
            .items(items)
            .footer(format!("Rust core v{} · GPUI", env!("CARGO_PKG_VERSION")))
            .compact(compact)
    }

    fn header(&self, compact: bool) -> PageHeader {
        let h = self.model.header();
        let (from, generation) = h.progress_tween;
        PageHeader::new(h.date, h.title, h.subtitle)
            .aside(
                Progress::new("Tiến độ", h.progress)
                    .tween(from, generation)
                    .full_width(compact),
            )
            .compact(compact)
    }

    fn composer(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.input.read(cx).focus_handle(cx).is_focused(window);
        let empty = self.input.read(cx).value().trim().is_empty();
        div()
            .key_context("TodoComposer")
            .on_action(cx.listener(|this, _: &FocusList, window, cx| {
                window.focus(&this.list_focus, cx);
                this.model.focus_list();
                cx.notify();
            }))
            .child(
                ComposerField::new(&self.input)
                    .state(if focused {
                        FieldState::Focused
                    } else {
                        FieldState::Idle
                    })
                    .error(self.model.error.clone().map(Into::into))
                    .trailing(
                        Button::primary("add", "Thêm")
                            .disabled(empty)
                            .on_click(cx.listener(|this, _, window, cx| this.add(window, cx))),
                    ),
            )
    }

    fn row(&self, spec: RowSpec, cx: &mut Context<Self>) -> ListRow {
        let id = spec.todo.id;
        let (toggle, star) = (self.store.clone(), self.store.clone());
        let star_button = spec.show_star.then(|| {
            let glyph = if spec.todo.important {
                Glyph::star_filled().pop(id, spec.star_animation)
            } else {
                Glyph::new(IconName::Star)
            };
            IconButton::new(("star", id), glyph)
                .tooltip(if spec.todo.important {
                    "Bỏ gắn sao (S)"
                } else {
                    "Gắn sao (S)"
                })
                .on_click(move |_, _, _| {
                    let _ = star.toggle_important(id);
                })
        });
        let delete_button = spec.show_delete.then(|| {
            IconButton::new(("remove", id), Glyph::new(IconName::Trash))
                .tooltip("Xoá (Delete)")
                .on_click(cx.listener(move |this, _, _, cx| this.delete(DeleteTarget::One(id), cx)))
        });
        let animation = match (spec.leaving, spec.enter) {
            (true, _) => RowAnimation::Leave,
            (false, Some(g)) => RowAnimation::Enter(g),
            _ => RowAnimation::None,
        };
        ListRow::new(id, spec.todo.title.clone())
            .checkbox(
                Checkbox::new(id, spec.todo.done)
                    .animate(spec.done_animation)
                    .on_toggle(move |_, _, _| {
                        let _ = toggle.toggle(id); // the diff stream re-renders us
                    }),
            )
            .done(spec.todo.done, spec.done_animation)
            .actions(star_button, delete_button)
            .selected(spec.selected)
            .divider(spec.divider)
            .animation(animation)
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                this.model.hover(id, *hovered);
                cx.notify();
            }))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.model.selected = Some(id);
                this.model.keyboard_nav = false;
                window.focus(&this.list_focus, cx);
                cx.notify();
            }))
    }

    fn list(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let list_focused = self.list_focus.is_focused(window);
        let entries = self.model.entries(list_focused);
        let filter = self.model.filter;
        let footer = self.model.footer();
        let empty = entries.is_empty().then(|| {
            let (title, body) = filter.empty_copy();
            EmptyState::new(empty_icon(filter), title, body).key(self.model.filter_generation)
        });
        let rows: Vec<AnyElement> = entries
            .into_iter()
            .map(|e| match e {
                Entry::Row(spec) => self.row(spec, cx).into_any_element(),
                Entry::CompletedGroup {
                    count,
                    open,
                    divider,
                } => SectionHeader::new("completed-group", format!("Đã xong · {count}"))
                    .open(open)
                    .divider(divider)
                    .on_toggle(cx.listener(|this, _, _, cx| {
                        this.model.show_completed = !this.model.show_completed;
                        cx.notify();
                    }))
                    .into_any_element(),
            })
            .collect();

        let samples = cfg!(debug_assertions).then(|| {
            Button::quiet("samples", "Thêm việc mẫu").on_click(cx.listener(|this, _, _, cx| {
                for title in SAMPLE_TASKS {
                    let _ = this.store.add(title);
                }
                this.model.set_filter(Filter::All);
                cx.notify();
            }))
        });
        let clear = footer.can_clear.then(|| {
            Button::quiet("clear", "Xoá việc đã xong")
                .on_click(cx.listener(|this, _, _, cx| this.delete(DeleteTarget::Completed, cx)))
        });

        div()
            .id("todo-list")
            .track_focus(&self.list_focus)
            .key_context("TodoList")
            // Pointer use inside the list hides the keyboard focus indicator again.
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.model.keyboard_nav {
                        this.model.keyboard_nav = false;
                        cx.notify();
                    }
                }),
            )
            .on_action(cx.listener(|this, _: &SelectNext, _, cx| {
                this.model.move_selection(1);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &SelectPrev, _, cx| {
                this.model.move_selection(-1);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleSelected, _, _| {
                this.on_selected(|s, id| {
                    let _ = s.toggle(id);
                })
            }))
            .on_action(cx.listener(|this, _: &StarSelected, _, _| {
                this.on_selected(|s, id| {
                    let _ = s.toggle_important(id);
                })
            }))
            .on_action(cx.listener(|this, _: &DeleteSelected, _, cx| {
                if let Some(id) = this.model.selected {
                    this.delete(DeleteTarget::One(id), cx);
                }
            }))
            .child(
                Card::new()
                    .focused(list_focused && self.model.keyboard_nav)
                    .crossfade(self.model.filter_generation)
                    .children(empty)
                    .children(rows)
                    .child(
                        ListFooter::new(footer.summary)
                            .action(samples)
                            .action(clear),
                    ),
            )
    }

    fn toast(&self, cx: &mut Context<Self>) -> Option<Toast> {
        let toast = self.model.toast.as_ref()?;
        let view = Toast::new(toast.id, toast.message.clone());
        Some(match toast.removal {
            Some(_) => view.action(
                "Hoàn tác",
                "Ctrl Z",
                cx.listener(|this, _, _, cx| this.undo(cx)),
            ),
            None => view,
        })
    }
}

impl Render for TodoScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = window.viewport_size().width;
        let compact_sidebar = width < px(COMPACT_SIDEBAR);
        let compact_header = width < px(COMPACT_HEADER);

        div()
            .size_full()
            .key_context("TodoScreen")
            .on_action(cx.listener(|this, _: &FocusComposer, window, cx| {
                this.input.update(cx, |input, cx| input.focus(window, cx));
            }))
            .on_action(cx.listener(|this, _: &Undo, _, cx| this.undo(cx)))
            .child(
                Page::new()
                    .compact(compact_sidebar)
                    .sidebar(self.sidebar(compact_sidebar, cx))
                    .child(self.header(compact_header))
                    .child(self.composer(window, cx))
                    .child(self.list(window, cx))
                    .overlay(self.toast(cx)),
            )
    }
}
