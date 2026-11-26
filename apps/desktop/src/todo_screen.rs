//! Todo list screen. Same shape as the iOS/Android screens (see spec/screens/todo-list.md):
//! - state mirrors the core list (snapshot + diffs),
//! - user actions call store methods,
//! - the UI is re-rendered from the diff stream, never mutated locally.

use std::sync::Arc;

use app_core::{Todo, TodoStore, Vector};
use futures_util::StreamExt;
use gpui_kit::component::{
    ActiveTheme as _, Sizable as _,
    button::{Button, ButtonVariants as _},
    checkbox::Checkbox,
    h_flex,
    input::{Input, InputEvent, InputState},
    v_flex,
};
use gpui_kit::{prelude::FluentBuilder as _, *};

pub struct TodoScreen {
    store: Arc<TodoStore>,
    /// Mirror of the core list, kept in sync by `_updates`.
    items: Vector<Todo>,
    input: Entity<InputState>,
    error: Option<SharedString>,
    _updates: Task<()>,
    _subscriptions: Vec<Subscription>,
}

impl TodoScreen {
    pub fn new(store: Arc<TodoStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("What needs to be done?"));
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

        Self {
            store,
            items,
            input,
            error: None,
            _updates: updates,
            _subscriptions: subscriptions,
        }
    }

    fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.input.read(cx).value();
        match self.store.add(&title) {
            Ok(_) => {
                self.error = None;
                self.input
                    .update(cx, |input, cx| input.set_value("", window, cx));
            }
            Err(err) => self.error = Some(err.to_string().into()),
        }
        cx.notify();
    }

    fn remaining(&self) -> usize {
        self.items.iter().filter(|t| !t.done).count()
    }
}

impl Render for TodoScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();

        let rows = self.items.iter().map(|todo| {
            let id = todo.id;
            let toggle_store = self.store.clone();
            let remove_store = self.store.clone();
            h_flex()
                .id(SharedString::from(format!("row-{id}")))
                .gap_3()
                .py_2()
                .border_b_1()
                .border_color(theme.border)
                .child(
                    Checkbox::new(SharedString::from(format!("todo-{id}")))
                        .checked(todo.done)
                        // Mutate the core; the diff stream re-renders us.
                        .on_click(move |_, _, _| {
                            let _ = toggle_store.toggle(id);
                        }),
                )
                .child(
                    div()
                        .flex_1()
                        .when(todo.done, |d| {
                            d.line_through().text_color(theme.muted_foreground)
                        })
                        .child(todo.title.clone()),
                )
                .child(
                    Button::new(SharedString::from(format!("remove-{id}")))
                        .ghost()
                        .small()
                        .label("Delete")
                        .on_click(move |_, _, _| {
                            let _ = remove_store.remove(id);
                        }),
                )
        });

        let clear_store = self.store.clone();
        v_flex()
            .size_full()
            .p_6()
            .gap_4()
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(
                div()
                    .text_2xl()
                    .font_weight(FontWeight::BOLD)
                    .child("Todos"),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(Input::new(&self.input).flex_1())
                    .child(
                        Button::new("add")
                            .primary()
                            .label("Add")
                            .on_click(cx.listener(|this, _, window, cx| this.add(window, cx))),
                    ),
            )
            .when_some(self.error.clone(), |el, err| {
                el.child(div().text_sm().text_color(theme.danger).child(err))
            })
            .child(
                v_flex()
                    .id("todo-list")
                    .flex_1()
                    .overflow_y_scroll()
                    .children(rows)
                    .when(self.items.is_empty(), |el| {
                        el.child(
                            div()
                                .text_color(theme.muted_foreground)
                                .child("Nothing to do 🎉"),
                        )
                    }),
            )
            .child(
                h_flex()
                    .justify_between()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(format!("{} remaining", self.remaining()))
                    .child(
                        Button::new("clear")
                            .ghost()
                            .small()
                            .label("Clear completed")
                            .on_click(move |_, _, _| {
                                clear_store.clear_completed();
                            }),
                    ),
            )
    }
}
