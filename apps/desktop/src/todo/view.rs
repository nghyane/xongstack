//! Todo screen view: wires the core store, the model, focus and timers together and
//! composes `app_ui` components. No styling here — a new look means a new component or
//! variant in `crates/ui`.

use std::rc::Rc;
use std::sync::Arc;

use app_core::{TodoError, TodoId, TodoStore};
use futures_util::StreamExt;
use gpui_kit::component::h_flex;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;

use app_ui::{
    AppBrand, AppShell, Button, ButtonSize, Checkbox, Chip, CommandPalette, EmptyState, Fade,
    FieldState, GroupHeader, Icon, IconButton, IconName, Label, ListRow, PageHeader, PaletteItem,
    PopupMenu, ProgressRing, RowAnimation, SearchField, TextField, ThemeMode, Toast, Tone, layout,
    motion,
};

use super::model::{DeleteTarget, Effect, Entry, Filter, RowSpec, SAMPLE_TASKS, TodoModel};
use crate::commands::{self, Command, mod_key};

actions!(
    todo,
    [
        SelectNext,
        SelectPrev,
        ToggleSelected,
        StarSelected,
        RenameSelected,
        DeleteSelected,
        FocusComposer,
        FocusList,
        Undo,
        OpenPalette,
        ClosePalette,
        PaletteNext,
        PalettePrev,
        CancelEdit,
        ShowAll,
        ShowActive,
        ShowImportant,
        ShowCompleted
    ]
);

/// Key map; the hints shown in the UI come from `Command::keys`.
///
/// List keys use `LIST`: the list adds `typing` to its context while one of its text fields
/// (composer, row editor) has focus, so typing "s", "n" or a space is never intercepted.
/// (Context predicates match any ancestor, so "TodoList" alone would also match inside
/// those fields — the bug this replaced.)
const LIST: &str = "TodoList && !typing";

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("down", SelectNext, Some(LIST)),
        KeyBinding::new("j", SelectNext, Some(LIST)),
        KeyBinding::new("up", SelectPrev, Some(LIST)),
        KeyBinding::new("k", SelectPrev, Some(LIST)),
        KeyBinding::new("space", ToggleSelected, Some(LIST)),
        // Alternates first: menus show the binding registered last.
        KeyBinding::new("f2", RenameSelected, Some(LIST)),
        KeyBinding::new("enter", RenameSelected, Some(LIST)),
        KeyBinding::new("s", StarSelected, Some(LIST)),
        KeyBinding::new("backspace", DeleteSelected, Some(LIST)),
        KeyBinding::new("delete", DeleteSelected, Some(LIST)),
        KeyBinding::new("n", FocusComposer, Some(LIST)),
        KeyBinding::new("secondary-n", FocusComposer, Some("TodoScreen")),
        KeyBinding::new("secondary-k", OpenPalette, Some("TodoScreen")),
        // Inside a text field the Input's own ctrl/cmd-z (text undo) wins: deeper context.
        KeyBinding::new("secondary-z", Undo, Some("TodoScreen")),
        KeyBinding::new("secondary-1", ShowAll, Some("TodoScreen")),
        KeyBinding::new("secondary-2", ShowActive, Some("TodoScreen")),
        KeyBinding::new("secondary-3", ShowImportant, Some("TodoScreen")),
        KeyBinding::new("secondary-4", ShowCompleted, Some("TodoScreen")),
        KeyBinding::new("escape", FocusList, Some("TodoComposer > Input")),
        KeyBinding::new("down", FocusList, Some("TodoComposer > Input")),
        KeyBinding::new("escape", CancelEdit, Some("RowEditor > Input")),
        KeyBinding::new("escape", ClosePalette, Some("Palette > Input")),
        KeyBinding::new("down", PaletteNext, Some("Palette > Input")),
        KeyBinding::new("up", PalettePrev, Some("Palette > Input")),
    ]);
}

fn empty_icon(f: Filter) -> IconName {
    match f {
        Filter::All => IconName::Sparkles,
        Filter::Active => IconName::PartyPopper,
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

struct PaletteState {
    query: Entity<InputState>,
    selected: usize,
    return_focus: Option<FocusHandle>,
    _events: Subscription,
}

pub struct TodoScreen {
    store: Arc<TodoStore>,
    pub model: TodoModel,
    composer: Entity<InputState>,
    editor: Entity<InputState>,
    list_focus: FocusHandle,
    palette: Option<PaletteState>,
    _toast_timer: Option<Task<()>>,
    _updates: Task<()>,
    _subscriptions: Vec<Subscription>,
}

impl TodoScreen {
    pub fn new(store: Arc<TodoStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let composer = cx.new(|cx| InputState::new(window, cx).placeholder("Việc gì tiếp theo?"));
        let editor = cx.new(|cx| InputState::new(window, cx));
        let subscriptions = vec![
            cx.subscribe_in(
                &composer,
                window,
                |this, _, event, window, cx| match event {
                    InputEvent::PressEnter { .. } => this.add(window, cx),
                    // Typing clears a stale error and re-evaluates the Add button.
                    InputEvent::Change => {
                        this.model.error = None;
                        cx.notify();
                    }
                    InputEvent::Focus | InputEvent::Blur => cx.notify(),
                },
            ),
            cx.subscribe_in(&editor, window, |this, _, event, window, cx| match event {
                InputEvent::PressEnter { .. } => this.commit_edit(window, cx),
                InputEvent::Change => {
                    this.model.edit_error = None;
                    cx.notify();
                }
                // Leaving the field keeps a valid edit and drops an invalid one.
                InputEvent::Blur => {
                    if this.model.editing.is_some() {
                        this.commit_edit(window, cx);
                        this.model.cancel_edit();
                        cx.notify();
                    }
                }
                InputEvent::Focus => {}
            }),
            app_ui::attach_window(window, cx),
        ];

        // Snapshot + diff stream, taken atomically by the core.
        let (items, mut stream) = store.subscribe();
        let updates = cx.spawn(async move |this, cx| {
            while let Some(batch) = stream.next().await {
                let alive = this.update(cx, |this, cx| {
                    let effects = this.model.apply_batch(batch);
                    this.run_effects(effects, cx);
                    cx.notify();
                });
                if alive.is_err() {
                    break; // screen closed
                }
            }
        });

        Self {
            store,
            model: TodoModel::new(items),
            composer,
            editor,
            list_focus: cx.focus_handle(),
            palette: None,
            _toast_timer: None,
            _updates: updates,
            _subscriptions: subscriptions,
        }
    }

    /// Scenario hook: composer text, focus, open palette, start renaming.
    pub fn prepare(
        &mut self,
        ui: &super::scenarios::Ui,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !ui.composer.is_empty() {
            let text = ui.composer.to_string();
            self.composer
                .update(cx, |input, cx| input.set_value(text, window, cx));
            self.model.error = None;
        }
        match ui.focus {
            InitialFocus::None => {}
            InitialFocus::Composer => self
                .composer
                .update(cx, |input, cx| input.focus(window, cx)),
            InitialFocus::List => {
                window.focus(&self.list_focus, cx);
                self.model.focus_list();
            }
        }
        if ui.rename {
            self.begin_edit(window, cx);
        }
        if let Some(query) = ui.palette {
            self.open_palette(window, cx);
            if let Some(p) = &self.palette {
                p.query.update(cx, |input, cx| {
                    input.set_value(query.to_string(), window, cx)
                });
            }
        }
        if let Some(id) = self.model.toast.as_ref().map(|t| t.id) {
            self.schedule_toast_dismiss(id, cx);
        }
    }

    fn run_effects(&mut self, effects: Vec<Effect>, cx: &mut Context<Self>) {
        for effect in effects {
            match effect {
                Effect::Settle(id, generation) => {
                    cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(motion::settle()).await;
                        let _ = this.update(cx, |this, cx| {
                            if this.model.finish_settle(id, generation) {
                                cx.notify();
                            }
                        });
                    })
                    .detach();
                }
            }
        }
    }

    // -- commands ------------------------------------------------------------------------

    /// Every user action ends here (keys, palette, menus, buttons).
    fn run(&mut self, command: Command, window: &mut Window, cx: &mut Context<Self>) {
        match command {
            Command::ShowList(f) => self.model.set_filter(f),
            Command::NewTask => self
                .composer
                .update(cx, |input, cx| input.focus(window, cx)),
            Command::ToggleSelected => self.on_selected(|s, id| s.toggle(id).map(drop), cx),
            Command::StarSelected => self.on_selected(|s, id| s.toggle_important(id).map(drop), cx),
            Command::RenameSelected => self.begin_edit(window, cx),
            Command::DeleteSelected => {
                if let Some(id) = self.model.selected {
                    self.delete(DeleteTarget::One(id), cx);
                }
            }
            Command::ClearCompleted => self.delete(DeleteTarget::Completed, cx),
            Command::Undo => {
                if let Some(removal) = self.model.take_undo()
                    && let Err(err) = self.store.restore(&removal)
                {
                    log(&err);
                    let id = self.model.undo_failed(removal, &err);
                    self.schedule_toast_dismiss(id, cx);
                }
            }
            Command::Theme(mode) => app_ui::set_theme_mode(mode, window, cx),
            Command::AddSamples => {
                if let Err(err) = self.store.add_many(&SAMPLE_TASKS) {
                    self.show_error(&err, cx);
                }
                self.model.set_filter(Filter::All);
            }
        }
        cx.notify();
    }

    /// Action handler that runs a command.
    fn on<A: Action>(
        command: Command,
    ) -> impl Fn(&mut Self, &A, &mut Window, &mut Context<Self>) + 'static {
        move |this, _, window, cx| this.run(command, window, cx)
    }

    fn on_selected(
        &mut self,
        f: impl FnOnce(&TodoStore, TodoId) -> Result<(), TodoError>,
        cx: &mut Context<Self>,
    ) {
        if let Some(id) = self.model.selected
            && let Err(err) = f(&self.store, id)
        {
            self.show_error(&err, cx);
        }
    }

    /// A change was not saved: the toast says so (and closes itself); the reason is logged.
    pub fn show_error(&mut self, err: &TodoError, cx: &mut Context<Self>) {
        log(err);
        let id = self.model.failed(err);
        self.schedule_toast_dismiss(id, cx);
    }

    /// The saved list could not be opened at launch (it is left untouched). This toast
    /// stays until another one replaces it: nothing done in this window will be kept.
    pub fn show_open_error(&mut self) {
        self.model
            .show_toast(super::model::OPEN_ERROR.into(), None, true);
    }

    /// Ticks or stars a row from a click (keys go through `run`). Rows on their way out
    /// take no clicks.
    fn toggle_row(&mut self, id: TodoId, star: bool, cx: &mut Context<Self>) {
        if self.model.is_leaving(id) {
            return;
        }
        let result = if star {
            self.store.toggle_important(id)
        } else {
            self.store.toggle(id)
        };
        if let Err(err) = result {
            self.show_error(&err, cx);
        }
    }

    fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.composer.read(cx).value();
        // Enter keeps the focus in the composer so the next task can be typed right away.
        if self.model.added(self.store.add(&title)) {
            self.composer
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
        cx.notify();
    }

    fn focus_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.list_focus, cx);
        self.model.focus_list();
        cx.notify();
    }

    fn begin_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(title) = self.model.begin_edit() {
            self.editor.update(cx, |input, cx| {
                input.set_value(title, window, cx);
                input.focus(window, cx);
            });
        }
        cx.notify();
    }

    fn commit_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.model.editing else { return };
        let title = self.editor.read(cx).value();
        let result = self.store.rename(id, &title);
        if let Err(err @ TodoError::Storage(_)) = &result {
            // Not a problem with the title: say so in a toast (it survives a blur that
            // closes the editor), keep the editor open on Enter so it can be retried.
            self.show_error(err, cx);
        } else if self.model.renamed(result) && !self.list_focus.contains_focused(window, cx) {
            window.focus(&self.list_focus, cx);
        }
        cx.notify();
    }

    /// Animates the rows out, then commits to the core and offers Undo.
    fn delete(&mut self, target: DeleteTarget, cx: &mut Context<Self>) {
        let Some(ids) = self.model.begin_delete(target) else {
            return;
        };
        cx.notify();
        let store = self.store.clone();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(motion::exit_commit()).await;
            let _ = this.update(cx, |this, cx| {
                // Exactly the rows that animated out, whatever was ticked meanwhile.
                let id = match store.remove_many(&ids) {
                    Ok(removal) if removal.is_empty() => return,
                    Ok(removal) => this.model.deleted(removal),
                    Err(err) => {
                        log(&err);
                        this.model.delete_failed(&ids, &err)
                    }
                };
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

    // -- palette -------------------------------------------------------------------------

    fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.palette.is_some() {
            return;
        }
        let query = cx.new(|cx| InputState::new(window, cx).placeholder("Tìm việc hoặc lệnh…"));
        let events = cx.subscribe_in(&query, window, |this, _, event, window, cx| match event {
            InputEvent::PressEnter { .. } => this.run_palette_selection(window, cx),
            InputEvent::Change => {
                if let Some(p) = &mut this.palette {
                    p.selected = 0;
                }
                cx.notify();
            }
            _ => {}
        });
        query.update(cx, |input, cx| input.focus(window, cx));
        self.palette = Some(PaletteState {
            query,
            selected: 0,
            return_focus: window.focused(cx),
            _events: events,
        });
        cx.notify();
    }

    fn close_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(p) = self.palette.take() {
            match p.return_focus {
                Some(handle) => window.focus(&handle, cx),
                None => window.focus(&self.list_focus, cx),
            }
        }
        cx.notify();
    }

    fn palette_entries(&self, cx: &App) -> Vec<commands::Entry> {
        match &self.palette {
            Some(p) => commands::search(&p.query.read(cx).value(), &self.model),
            None => Vec::new(),
        }
    }

    /// A palette result: reveal a task, or run a command.
    fn open_entry(&mut self, entry: commands::Entry, window: &mut Window, cx: &mut Context<Self>) {
        self.close_palette(window, cx);
        match entry {
            commands::Entry::Task { id, .. } => {
                if self.model.reveal(id) {
                    window.focus(&self.list_focus, cx);
                }
                cx.notify();
            }
            commands::Entry::Run(command) => self.run(command, window, cx),
        }
    }

    fn move_palette(&mut self, delta: isize, cx: &mut Context<Self>) {
        let len = self.palette_entries(cx).len();
        if let Some(p) = &mut self.palette
            && len > 0
        {
            p.selected = (p.selected as isize + delta).rem_euclid(len as isize) as usize;
            cx.notify();
        }
    }

    fn run_palette_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let index = self.palette.as_ref().map_or(0, |p| p.selected);
        if let Some(entry) = self.palette_entries(cx).get(index).cloned() {
            self.open_entry(entry, window, cx);
        }
    }

    // -- composition -----------------------------------------------------------------------

    /// Top bar: app name left; search and theme right.
    fn toolbar(&self, compact: bool, cx: &mut Context<Self>) -> (AppBrand, AnyElement) {
        let open_palette = cx.listener(|this, _, window, cx| this.open_palette(window, cx));
        let search = if compact {
            IconButton::new("search", Icon::new(IconName::Search))
                .tooltip(format!("Tìm việc hoặc lệnh ({})", mod_key!("K")))
                .on_click(open_palette)
                .into_any_element()
        } else {
            SearchField::new("search", "Tìm việc hoặc lệnh")
                .kbd(mod_key!("K"))
                .on_click(open_palette)
                .into_any_element()
        };
        // One quiet control cycles the theme; every mode is also in the palette.
        let mode = app_ui::theme_mode(cx);
        let next = match mode {
            ThemeMode::System => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::System,
        };
        let theme = IconButton::new("theme", Icon::new(Command::Theme(mode).icon()))
            .tooltip(format!(
                "{} → {}",
                Command::Theme(mode).label_for(None),
                Command::Theme(next).label_for(None)
            ))
            .on_click(
                cx.listener(move |this, _, window, cx| this.run(Command::Theme(next), window, cx)),
            );
        (
            AppBrand::new(crate::project::NAME),
            h_flex().child(search).child(theme).into_any_element(),
        )
    }

    /// The four lists as chips under the title (same structure as iOS / Android).
    fn filters(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        h_flex()
            .flex_wrap()
            .gap(px(layout::TIGHT))
            .children(Filter::ALL.map(|f| {
                Chip::new(
                    SharedString::from(format!("filter-{f:?}")),
                    commands::list_icon(f),
                    f.label(),
                )
                .count(self.model.count(f))
                .selected(f == self.model.filter)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.run(Command::ShowList(f), window, cx)
                }))
            }))
    }

    fn header(&self) -> PageHeader {
        let h = self.model.header();
        let (from, generation) = h.progress_tween;
        PageHeader::new(h.title, h.subtitle).meta(
            h.progress
                .map(|p| ProgressRing::new(p).tween(from, generation)),
        )
    }

    fn composer(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let focused = self.composer.read(cx).focus_handle(cx).is_focused(window);
        let empty = self.composer.read(cx).value().trim().is_empty();
        let add = (!empty).then(|| {
            IconButton::new("add", Icon::new(IconName::ArrowUp))
                .filled()
                .tooltip("Thêm (Enter)")
                .on_click(cx.listener(|this, _, window, cx| this.add(window, cx)))
        });
        div()
            .key_context("TodoComposer")
            .on_action(cx.listener(|this, _: &FocusList, window, cx| this.focus_list(window, cx)))
            .child(
                TextField::filled(&self.composer)
                    .leading(Icon::new(IconName::Plus))
                    .state(if focused {
                        FieldState::Focused
                    } else {
                        FieldState::Idle
                    })
                    .error(self.model.error.clone().map(Into::into))
                    .trailing(div().children(add)),
            )
    }

    fn row(&self, spec: RowSpec, cx: &mut Context<Self>) -> AnyElement {
        let id = spec.todo.id;
        let star_button = spec.show_star.then(|| {
            let icon = if spec.todo.important {
                Icon::star_filled().pop(id, spec.star_animation)
            } else {
                Icon::new(IconName::Star)
            };
            IconButton::new(("star", id), icon)
                .tooltip(Command::StarSelected.label_for(Some(&spec.todo)))
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_row(id, true, cx)))
        });
        let delete_button = spec.show_delete.then(|| {
            IconButton::new(("remove", id), Icon::new(IconName::Trash))
                .tooltip("Xoá (Delete)")
                .on_click(cx.listener(move |this, _, _, cx| this.delete(DeleteTarget::One(id), cx)))
        });
        let animation = match (spec.leaving, spec.enter) {
            (true, _) => RowAnimation::Leave,
            (false, Some(g)) => RowAnimation::Enter(g),
            _ => RowAnimation::None,
        };
        let editor = spec.editing.then(|| {
            div()
                .flex_1()
                .key_context("RowEditor")
                .on_action(cx.listener(|this, _: &CancelEdit, window, cx| {
                    this.model.cancel_edit();
                    this.focus_list(window, cx);
                }))
                .child(TextField::inline(&self.editor))
        });

        // Context menu: the same commands as the keyboard, dispatched to the list.
        let focus = self.list_focus.clone();
        let todo = spec.todo.clone();
        let menu = Rc::new(
            move |menu: PopupMenu, _: &mut Window, _: &mut Context<PopupMenu>| {
                let label = |c: Command| c.label_for(Some(&todo));
                menu.action_context(focus.clone())
                    .menu_with_icon(
                        label(Command::ToggleSelected),
                        Command::ToggleSelected.icon_for(Some(&todo)),
                        Box::new(ToggleSelected),
                    )
                    .menu_with_icon(
                        label(Command::StarSelected),
                        Command::StarSelected.icon_for(Some(&todo)),
                        Box::new(StarSelected),
                    )
                    .menu_with_icon(
                        label(Command::RenameSelected),
                        Command::RenameSelected.icon(),
                        Box::new(RenameSelected),
                    )
                    .separator()
                    .menu_with_icon(
                        label(Command::DeleteSelected),
                        Command::DeleteSelected.icon(),
                        Box::new(DeleteSelected),
                    )
            },
        );

        let row = ListRow::new(id, spec.todo.title.clone())
            .checkbox(
                Checkbox::new(id, spec.todo.done)
                    .animate(spec.done_animation)
                    .on_toggle(cx.listener(move |this, _, _, cx| this.toggle_row(id, false, cx))),
            )
            .done(spec.todo.done, spec.done_animation)
            .editor(editor)
            .action(star_button)
            .action(delete_button)
            .selected(spec.selected)
            .animation(animation)
            .menu(menu)
            .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                this.model.hover(id, *hovered);
                cx.notify();
            }))
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                this.model.select(id);
                window.focus(&this.list_focus, cx);
                if event.click_count() >= 2 {
                    this.begin_edit(window, cx);
                }
                cx.notify();
            }))
            .on_right_mouse_down(cx.listener(move |this, _, window, cx| {
                this.model.select(id);
                window.focus(&this.list_focus, cx);
                cx.notify();
            }));

        match (spec.editing, self.model.edit_error.clone()) {
            (true, Some(error)) => div()
                .child(row)
                .child(
                    div()
                        .pl(px(layout::TEXT))
                        .pb(px(layout::TIGHT))
                        .child(Label::caption(error).tone(Tone::Danger)),
                )
                .into_any_element(),
            _ => row.into_any_element(),
        }
    }

    fn list(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let list_focused = self.list_focus.contains_focused(window, cx);
        let entries = self.model.entries(list_focused);
        let filter = self.model.filter;
        // The composer sits right above, so the empty state carries no button of its own.
        let empty = entries.is_empty().then(|| {
            let (title, body) = filter.empty_copy();
            EmptyState::new(empty_icon(filter), title, body)
                .celebrate(self.model.celebrates())
                .key(self.model.filter_generation)
        });
        let can_clear = self.model.can_clear_completed();
        let rows: Vec<AnyElement> = entries
            .into_iter()
            .map(|e| match e {
                Entry::Row(spec) => self.row(spec, cx),
                Entry::CompletedGroup { count, open } => div()
                    .pt(px(layout::STACK))
                    .child(
                        GroupHeader::new("completed-group", "Đã xong", count)
                            .open(open)
                            .action(can_clear.then(|| {
                                Button::ghost("clear", "Xoá hết")
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.run(Command::ClearCompleted, window, cx)
                                    }))
                            }))
                            .on_toggle(cx.listener(|this, _, _, cx| {
                                this.model.toggle_completed_group();
                                cx.notify();
                            })),
                    )
                    .into_any_element(),
            })
            .collect();

        let typing = self.composer.read(cx).focus_handle(cx).is_focused(window)
            || self.editor.read(cx).focus_handle(cx).is_focused(window);
        div()
            .id("todo-list")
            .track_focus(&self.list_focus)
            .key_context(if typing {
                "TodoList typing"
            } else {
                "TodoList"
            })
            .on_action(cx.listener(|this, _: &SelectNext, _, cx| {
                this.model.move_selection(1);
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &SelectPrev, _, cx| {
                this.model.move_selection(-1);
                cx.notify();
            }))
            .on_action(cx.listener(Self::on::<ToggleSelected>(Command::ToggleSelected)))
            .on_action(cx.listener(Self::on::<StarSelected>(Command::StarSelected)))
            .on_action(cx.listener(Self::on::<RenameSelected>(Command::RenameSelected)))
            .on_action(cx.listener(Self::on::<DeleteSelected>(Command::DeleteSelected)))
            .child(self.composer(window, cx))
            .child(div().h(px(layout::STACK)))
            .children(empty)
            .child(Fade::new(self.model.filter_generation).children(rows))
    }

    fn palette(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let p = self.palette.as_ref()?;
        let items: Vec<PaletteItem> =
            self.palette_entries(cx)
                .into_iter()
                .enumerate()
                .map(|(i, entry)| {
                    let item = match &entry {
                        commands::Entry::Task { title, done, .. } => PaletteItem::new(
                            entry.group(),
                            if *done {
                                IconName::CircleCheck
                            } else {
                                IconName::Circle
                            },
                            title.clone(),
                        ),
                        commands::Entry::Run(c) => PaletteItem::new(
                            c.group(),
                            c.icon_for(self.model.selected_todo()),
                            c.label(&self.model),
                        )
                        .keys(c.keys()),
                    };
                    item.selected(i == p.selected).on_click(cx.listener(
                        move |this, _, window, cx| this.open_entry(entry.clone(), window, cx),
                    ))
                })
                .collect();
        Some(
            div()
                .key_context("Palette")
                .on_action(
                    cx.listener(|this, _: &ClosePalette, window, cx| {
                        this.close_palette(window, cx)
                    }),
                )
                .on_action(cx.listener(|this, _: &PaletteNext, _, cx| this.move_palette(1, cx)))
                .on_action(cx.listener(|this, _: &PalettePrev, _, cx| this.move_palette(-1, cx)))
                .child(CommandPalette::new(&p.query).items(items)),
        )
    }

    fn toast(&self, cx: &mut Context<Self>) -> Option<Toast> {
        let toast = self.model.toast.as_ref()?;
        // One shape, one meaning: trash only for "deleted", the alert circle for problems.
        let icon = if toast.problem {
            IconName::CircleAlert
        } else {
            IconName::Trash
        };
        let view = Toast::new(toast.id, toast.message.clone()).icon(icon);
        Some(match toast.removal {
            Some(_) => view.action(
                "Hoàn tác",
                mod_key!("Z"),
                cx.listener(|this, _, window, cx| this.run(Command::Undo, window, cx)),
            ),
            None => view,
        })
    }
}

impl Render for TodoScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let compact = window.viewport_size().width < px(layout::COMPACT_BREAK);
        let (brand, actions) = self.toolbar(compact, cx);
        div()
            .size_full()
            .key_context("TodoScreen")
            .on_action(cx.listener(Self::on::<FocusComposer>(Command::NewTask)))
            .on_action(cx.listener(Self::on::<Undo>(Command::Undo)))
            .on_action(cx.listener(Self::on::<ShowAll>(Command::ShowList(Filter::All))))
            .on_action(cx.listener(Self::on::<ShowActive>(Command::ShowList(Filter::Active))))
            .on_action(cx.listener(Self::on::<ShowImportant>(Command::ShowList(
                Filter::Important,
            ))))
            .on_action(cx.listener(Self::on::<ShowCompleted>(Command::ShowList(
                Filter::Completed,
            ))))
            .on_action(
                cx.listener(|this, _: &OpenPalette, window, cx| this.open_palette(window, cx)),
            )
            .child(
                AppShell::new()
                    .compact(compact)
                    .toolbar(brand, actions)
                    .header(self.header())
                    .child(self.filters(cx))
                    .child(self.list(window, cx))
                    .toast(self.toast(cx))
                    .modal(
                        self.palette(cx),
                        cx.listener(|this, _, window, cx| this.close_palette(window, cx)),
                    ),
            )
    }
}

#[cfg(test)]
#[path = "view_tests.rs"]
mod tests;

/// Storage failures reach the user as a short toast; the reason goes to the log.
fn log(err: &TodoError) {
    if let TodoError::Storage(reason) = err {
        eprintln!("app_desktop: {reason}");
    }
}
