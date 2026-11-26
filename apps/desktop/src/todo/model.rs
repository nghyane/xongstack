//! Todo screen state and every decision the screen makes, with no GPUI types.
//!
//! The view (`view.rs`) owns timers, focus and the window; it calls into this model and
//! renders what `header()` and `entries()` return. Everything here is unit-tested below.

use std::collections::{HashMap, HashSet};

use app_core::{Removal, Todo, TodoError, TodoId, Vector, VectorDiff};

// ---------------------------------------------------------------------------------------
// Smart lists — display only (spec/screens/todo-list.md)
// ---------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Filter {
    All,
    Active,
    Important,
    Completed,
}

impl Filter {
    pub const ALL: [Filter; 4] = [Self::All, Self::Active, Self::Important, Self::Completed];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Tất cả",
            Self::Active => "Đang làm",
            Self::Important => "Quan trọng",
            Self::Completed => "Đã xong",
        }
    }

    pub fn matches(self, t: &Todo) -> bool {
        match self {
            Self::All => true,
            Self::Active => !t.done,
            Self::Important => t.important,
            Self::Completed => t.done,
        }
    }

    /// Lists that move finished items into a collapsible group at the bottom.
    pub fn groups_completed(self) -> bool {
        matches!(self, Self::All | Self::Important)
    }

    /// (title, body) of the empty state.
    pub fn empty_copy(self) -> (&'static str, &'static str) {
        match self {
            Self::All => (
                "Bắt đầu từ một việc nhỏ",
                "Gõ vào ô phía trên rồi nhấn Enter.",
            ),
            Self::Active => ("Xong hết rồi", "Nghỉ tay chút đi."),
            Self::Important => (
                "Chưa có việc quan trọng",
                "Gắn sao để việc gấp nổi lên đây.",
            ),
            Self::Completed => ("Chưa xong việc nào", "Tick một việc — nhẹ cả người."),
        }
    }
}

// ---------------------------------------------------------------------------------------
// What the view renders
// ---------------------------------------------------------------------------------------

pub struct Header {
    pub title: &'static str,
    pub subtitle: String,
    /// None when the list is empty (a 0% bar says nothing).
    pub progress: Option<f32>,
    /// (from, generation): animate the bar from `from`; generation 0 = no animation.
    pub progress_tween: (f32, u64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct RowSpec {
    pub todo: Todo,
    pub selected: bool,
    pub editing: bool,
    pub show_star: bool,
    pub show_delete: bool,
    pub enter: Option<u64>,
    pub done_animation: Option<u64>,
    pub star_animation: Option<u64>,
    pub leaving: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Entry {
    Row(RowSpec),
    /// "Đã xong · n", collapsible, with "Xoá hết".
    CompletedGroup {
        count: usize,
        open: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeleteTarget {
    One(TodoId),
    Completed,
}

/// Work the view must schedule (the model has no clock).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Call `finish_settle(id)` after `motion::settle()` — the row stays put so the user
    /// sees the checkbox animation before it moves into the "Đã xong" group.
    /// Start the timer; then `finish_settle(id, generation)`. A newer tick or an untick
    /// makes an older timer stale.
    Settle(TodoId, u64),
}

pub struct Toast {
    pub id: u64,
    pub message: String,
    /// Present → the toast offers Undo.
    pub removal: Option<Removal>,
    /// Something went wrong (shown with the alert icon, not the trash icon).
    pub problem: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowMotion {
    Enter(u64),
    Done(u64),
    Star(u64),
}

// ---------------------------------------------------------------------------------------
// Model
// ---------------------------------------------------------------------------------------

pub struct TodoModel {
    /// Mirror of the core list; changed only by `apply_batch`.
    items: Vector<Todo>,
    pub filter: Filter,
    /// Composer validation error.
    pub error: Option<String>,
    pub selected: Option<TodoId>,
    pub hovered: Option<TodoId>,
    /// Row being renamed and its validation error.
    pub editing: Option<TodoId>,
    pub edit_error: Option<String>,
    show_completed: bool,
    pub toast: Option<Toast>,
    /// Replays the list crossfade / empty-state entrance on filter change (0 = never).
    pub filter_generation: u64,

    motion: HashMap<TodoId, RowMotion>,
    leaving: HashSet<TodoId>,
    /// Rows that just got ticked and stay in place for a moment: id → timer generation.
    settling: HashMap<TodoId, u64>,
    progress_tween: (f32, u64),
    next_generation: u64,
}

impl TodoModel {
    pub fn new(items: Vector<Todo>) -> Self {
        Self {
            items,
            filter: Filter::All,
            error: None,
            selected: None,
            hovered: None,
            editing: None,
            edit_error: None,
            show_completed: true,
            toast: None,
            filter_generation: 0,
            motion: HashMap::new(),
            leaving: HashSet::new(),
            settling: HashMap::new(),
            progress_tween: (0., 0),
            next_generation: 0,
        }
    }

    fn bump(&mut self) -> u64 {
        self.next_generation += 1;
        self.next_generation
    }

    // -- core updates ----------------------------------------------------------------------

    /// Applies a batch of core diffs. Diffs are inspected *before* they are applied to
    /// decide what animates (enter, checkbox, star, progress).
    pub fn apply_batch(&mut self, batch: Vec<VectorDiff<Todo>>) -> Vec<Effect> {
        let before = progress_of(&self.items);
        let mut effects = Vec::new();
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
                    if let Some((was_done, was_important)) =
                        self.items.get(*index).map(|o| (o.done, o.important))
                    {
                        let g = self.bump();
                        if was_done != value.done {
                            self.motion.insert(value.id, RowMotion::Done(g));
                            if value.done && self.filter.groups_completed() {
                                self.settling.insert(value.id, g);
                                effects.push(Effect::Settle(value.id, g));
                            } else {
                                // Unticked while settling: its timer must not move it later.
                                self.settling.remove(&value.id);
                            }
                        } else if !was_important && value.important {
                            self.motion.insert(value.id, RowMotion::Star(g));
                        }
                    }
                }
                _ => {}
            }
            diff.apply(&mut self.items);
        }

        // Forget state of rows that are gone.
        let present: HashSet<TodoId> = self.items.iter().map(|t| t.id).collect();
        self.motion.retain(|id, _| present.contains(id));
        self.leaving.retain(|id| present.contains(id));
        self.settling.retain(|id, _| present.contains(id));
        self.hovered = self.hovered.filter(|id| present.contains(id));
        self.selected = self.selected.filter(|id| present.contains(id));
        if self.editing.is_some_and(|id| !present.contains(&id)) {
            self.cancel_edit();
        }

        let after = progress_of(&self.items);
        if (after - before).abs() > f32::EPSILON {
            self.progress_tween = (before, self.bump());
        }
        self.keep_selection_visible();
        effects
    }

    /// The settle delay is over: the row moves to the completed group, entering there.
    /// A stale timer (the row was unticked, or ticked again since) does nothing.
    pub fn finish_settle(&mut self, id: TodoId, generation: u64) -> bool {
        if self.settling.get(&id) != Some(&generation) {
            return false;
        }
        self.settling.remove(&id);
        let g = self.bump();
        self.motion.insert(id, RowMotion::Enter(g));
        self.keep_selection_visible();
        true
    }

    /// Folds or unfolds the "Đã xong" group.
    pub fn toggle_completed_group(&mut self) {
        self.show_completed = !self.show_completed;
        self.keep_selection_visible();
    }

    /// The selection (and a rename) always points at a row the user can see: when filters,
    /// folding or settling hide it, it moves to the next visible row, else the previous one.
    fn keep_selection_visible(&mut self) {
        let visible = self.navigable_ids();
        if self.editing.is_some_and(|id| !visible.contains(&id)) {
            self.cancel_edit();
        }
        let Some(sel) = self.selected else { return };
        if visible.contains(&sel) {
            return;
        }
        let order: Vec<TodoId> = self.items.iter().map(|t| t.id).collect();
        self.selected = order.iter().position(|id| *id == sel).and_then(|p| {
            order[p + 1..]
                .iter()
                .find(|id| visible.contains(id))
                .or_else(|| order[..p].iter().rev().find(|id| visible.contains(id)))
                .copied()
        });
    }

    // -- user actions ------------------------------------------------------------------------

    /// Result of `store.add`. Returns true when the composer should be cleared.
    pub fn added(&mut self, result: Result<Todo, TodoError>) -> bool {
        match result {
            Ok(todo) => {
                self.error = None;
                if !self.filter.matches(&todo) {
                    self.set_filter(Filter::All);
                }
                true
            }
            Err(err) => {
                self.error = Some(localize_error(&err));
                false
            }
        }
    }

    pub fn set_filter(&mut self, filter: Filter) {
        if self.filter != filter {
            self.filter = filter;
            self.filter_generation = self.bump();
            self.selected = None;
            self.cancel_edit();
        }
    }

    pub fn hover(&mut self, id: TodoId, hovered: bool) {
        if hovered {
            self.hovered = Some(id);
        } else if self.hovered == Some(id) {
            self.hovered = None;
        }
    }

    pub fn select(&mut self, id: TodoId) {
        if self.editing != Some(id) {
            self.cancel_edit();
        }
        self.selected = Some(id);
    }

    /// Starts renaming the selected row. Returns its current title for the editor.
    pub fn begin_edit(&mut self) -> Option<String> {
        let id = self.selected?;
        let todo = self.items.iter().find(|t| t.id == id)?;
        if self.leaving.contains(&id) {
            return None;
        }
        self.editing = Some(id);
        self.edit_error = None;
        Some(todo.title.clone())
    }

    /// Result of `store.rename`. Returns true when editing is over.
    pub fn renamed(&mut self, result: Result<Todo, TodoError>) -> bool {
        match result {
            Ok(_) => {
                self.cancel_edit();
                true
            }
            Err(err) => {
                self.edit_error = Some(localize_error(&err));
                false
            }
        }
    }

    pub fn cancel_edit(&mut self) {
        self.editing = None;
        self.edit_error = None;
    }

    /// Starts the exit animation and returns the rows that leave; `None` when there is
    /// nothing to delete or they are already leaving. After the animation the view removes
    /// exactly these ids (`store.remove_many`), so nothing ticked meanwhile goes with them.
    pub fn begin_delete(&mut self, target: DeleteTarget) -> Option<Vec<TodoId>> {
        let ids: Vec<TodoId> = match target {
            DeleteTarget::One(id) => vec![id],
            DeleteTarget::Completed => self.items.iter().filter(|t| t.done).map(|t| t.id).collect(),
        };
        if ids.is_empty() || ids.iter().any(|id| self.leaving.contains(id)) {
            return None;
        }
        if let Some(sel) = self.selected
            && ids.contains(&sel)
        {
            self.selected = self.neighbor_of(sel, &ids);
        }
        if self.editing.is_some_and(|id| ids.contains(&id)) {
            self.cancel_edit();
        }
        self.leaving.extend(ids.iter().copied());
        Some(ids)
    }

    /// A leaving row is on its way out: it takes no clicks and no keys.
    pub fn is_leaving(&self, id: TodoId) -> bool {
        self.leaving.contains(&id)
    }

    /// The core removed rows: offer Undo. Returns the toast id (for the dismiss timer).
    pub fn deleted(&mut self, removal: Removal) -> u64 {
        let message = match removal.len() {
            1 => {
                let title = removal
                    .todos()
                    .next()
                    .map(|t| t.title.clone())
                    .unwrap_or_default();
                format!("Đã xoá “{}”", ellipsize(&title, 32))
            }
            n => format!("Đã xoá {n} việc đã xong"),
        };
        self.show_toast(message, Some(removal), false)
    }

    /// A change was not saved (the core changed nothing): say so. Returns the toast id.
    pub fn failed(&mut self, err: &TodoError) -> u64 {
        self.show_toast(localize_error(err), None, true)
    }

    /// Deleting failed after the exit animation: the rows come back, the toast says why.
    pub fn delete_failed(&mut self, ids: &[TodoId], err: &TodoError) -> u64 {
        self.leaving.retain(|id| !ids.contains(id));
        self.failed(err)
    }

    /// Undo was not saved: keep the removal on the toast so Undo can be tried again.
    pub fn undo_failed(&mut self, removal: Removal, err: &TodoError) -> u64 {
        self.show_toast(localize_error(err), Some(removal), true)
    }

    pub fn show_toast(&mut self, message: String, removal: Option<Removal>, problem: bool) -> u64 {
        let id = self.bump();
        self.toast = Some(Toast {
            id,
            message,
            removal,
            problem,
        });
        id
    }

    pub fn dismiss_toast(&mut self, id: u64) -> bool {
        let matches = self.toast.as_ref().is_some_and(|t| t.id == id);
        if matches {
            self.toast = None;
        }
        matches
    }

    /// Takes the pending removal for `store.restore`; rows come back through the diff
    /// stream (Insert → enter animation).
    pub fn take_undo(&mut self) -> Option<Removal> {
        self.toast.take().and_then(|t| t.removal)
    }

    // -- selection -----------------------------------------------------------------------------

    /// Rows the keyboard moves through, in display order.
    pub fn navigable_ids(&self) -> Vec<TodoId> {
        let (open, done) = self.partition();
        let mut ids: Vec<TodoId> = open.iter().map(|t| t.id).collect();
        if !self.filter.groups_completed() || self.show_completed {
            ids.extend(done.iter().map(|t| t.id));
        }
        ids.retain(|id| !self.leaving.contains(id));
        ids
    }

    /// Next row after `id` that is not being removed, else the previous one.
    fn neighbor_of(&self, id: TodoId, removing: &[TodoId]) -> Option<TodoId> {
        let ids: Vec<TodoId> = self
            .navigable_ids()
            .into_iter()
            .filter(|x| *x == id || !removing.contains(x))
            .collect();
        let pos = ids.iter().position(|x| *x == id)?;
        ids.get(pos + 1)
            .or_else(|| pos.checked_sub(1).and_then(|p| ids.get(p)))
            .copied()
    }

    pub fn move_selection(&mut self, delta: isize) {
        let ids = self.navigable_ids();
        if ids.is_empty() {
            return;
        }
        let next = match self.selected.and_then(|s| ids.iter().position(|x| *x == s)) {
            Some(pos) => (pos as isize + delta).clamp(0, ids.len() as isize - 1) as usize,
            None if delta >= 0 => 0,
            None => ids.len() - 1,
        };
        self.cancel_edit();
        self.selected = Some(ids[next]);
    }

    /// Focus moved to the list: select the first row if none.
    pub fn focus_list(&mut self) {
        if self.selected.is_none() {
            self.selected = self.navigable_ids().first().copied();
        }
    }

    /// Every task, in core order (palette search).
    pub fn todos(&self) -> impl Iterator<Item = &Todo> {
        self.items.iter()
    }

    /// Brings a task into view and selects it: switches to "Tất cả" if the current list
    /// hides it, opens the "Đã xong" group if it is folded there.
    pub fn reveal(&mut self, id: TodoId) -> bool {
        let Some(todo) = self.items.iter().find(|t| t.id == id).cloned() else {
            return false;
        };
        if !self.filter.matches(&todo) {
            self.set_filter(Filter::All);
        }
        if todo.done && self.filter.groups_completed() {
            self.show_completed = true;
        }
        self.select(id);
        true
    }

    pub fn selected_todo(&self) -> Option<&Todo> {
        let id = self.selected?;
        self.items.iter().find(|t| t.id == id)
    }

    // -- render data -------------------------------------------------------------------------

    pub fn count(&self, filter: Filter) -> usize {
        self.items.iter().filter(|t| filter.matches(t)).count()
    }

    /// Visible items split into (open, finished). Settling rows stay with the open ones.
    fn partition(&self) -> (Vec<Todo>, Vec<Todo>) {
        let visible = self
            .items
            .iter()
            .filter(|t| self.filter.matches(t))
            .cloned();
        if self.filter.groups_completed() {
            visible.partition(|t| !t.done || self.settling.contains_key(&t.id))
        } else {
            (visible.collect(), Vec::new())
        }
    }

    pub fn header(&self) -> Header {
        let done = self.count(Filter::Completed);
        let remaining = self.items.len() - done;
        let subtitle = match (remaining, done) {
            (0, 0) => "Chưa có việc nào".to_string(),
            (0, d) => format!("Xong cả {d} việc"),
            (r, 0) => format!("Còn {r} việc"),
            (r, d) => format!("Còn {r} việc · xong {d}"),
        };
        Header {
            title: self.filter.label(),
            subtitle,
            progress: (!self.items.is_empty()).then(|| progress_of(&self.items)),
            progress_tween: self.progress_tween,
        }
    }

    /// List content in display order. `list_focused`: selection is drawn only while the
    /// list has focus.
    pub fn entries(&self, list_focused: bool) -> Vec<Entry> {
        let (open, done) = self.partition();
        let grouped = self.filter.groups_completed() && !done.is_empty();
        let mut out = Vec::new();
        let row = |todo: Todo, out: &mut Vec<Entry>| {
            let id = todo.id;
            let editing = self.editing == Some(id);
            let selected = list_focused && self.selected == Some(id);
            let active = (self.hovered == Some(id) || selected) && !editing;
            let m = self.motion.get(&id).copied();
            out.push(Entry::Row(RowSpec {
                selected,
                editing,
                // Hidden actions are not rendered at all (no invisible click targets).
                show_star: todo.important && !editing || active,
                show_delete: active,
                enter: match m {
                    Some(RowMotion::Enter(g)) => Some(g),
                    _ => None,
                },
                done_animation: match m {
                    Some(RowMotion::Done(g)) => Some(g),
                    _ => None,
                },
                star_animation: match m {
                    Some(RowMotion::Star(g)) => Some(g),
                    _ => None,
                },
                leaving: self.leaving.contains(&id),
                todo,
            }));
        };
        for t in open {
            row(t, &mut out);
        }
        if grouped {
            out.push(Entry::CompletedGroup {
                count: done.len(),
                open: self.show_completed,
            });
        }
        if !grouped || self.show_completed {
            for t in done {
                row(t, &mut out);
            }
        }
        out
    }

    /// The empty state is a celebration when everything is done (not when nothing exists).
    pub fn celebrates(&self) -> bool {
        self.filter == Filter::Active && self.count(Filter::Completed) > 0
    }

    pub fn can_clear_completed(&self) -> bool {
        self.count(Filter::Completed) > 0
    }
}

// ---------------------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------------------

pub const SAMPLE_TASKS: [&str; 4] = [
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

/// Shown when a change could not be saved (same copy on iOS and Android).
pub const STORAGE_ERROR: &str = "Chưa lưu được thay đổi. Thử lại nhé.";
/// Shown at launch when the saved list cannot be read; the file is left untouched.
pub const OPEN_ERROR: &str = "Không mở được dữ liệu đã lưu. Lần này chưa lưu thay đổi.";

fn localize_error(err: &TodoError) -> String {
    match err {
        TodoError::EmptyTitle => "Hãy nhập nội dung công việc.".into(),
        TodoError::TitleTooLong { max } => format!("Nội dung quá dài (tối đa {max} ký tự)."),
        TodoError::NotFound(_) => "Công việc này không còn tồn tại.".into(),
        TodoError::Storage(_) => STORAGE_ERROR.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::{DeleteTarget, Effect, Entry, Filter, TodoModel};
    use app_core::TodoError;
    use app_core::{TodoStore, Vector, VectorDiff};
    use futures_util::{FutureExt as _, StreamExt};

    /// A store plus a model fed by its real diff stream.
    struct Harness {
        store: TodoStore,
        model: TodoModel,
        stream: app_core::TodoStream,
    }

    impl Harness {
        fn new(titles: &[&str]) -> Self {
            let store = TodoStore::new();
            for t in titles {
                store.add(t).unwrap();
            }
            let (items, stream) = store.subscribe();
            Self {
                store,
                model: TodoModel::new(items),
                stream,
            }
        }
        fn sync(&mut self) -> Vec<Effect> {
            let mut effects = Vec::new();
            while let Some(Some(batch)) = self.stream.next().now_or_never() {
                effects.extend(self.model.apply_batch(batch));
            }
            effects
        }
        fn id(&self, i: usize) -> app_core::TodoId {
            self.store.items()[i].id
        }
        fn rows(&self) -> Vec<String> {
            self.model
                .entries(true)
                .into_iter()
                .map(|e| match e {
                    Entry::Row(r) => r.todo.title,
                    Entry::CompletedGroup { count, .. } => format!("[done {count}]"),
                })
                .collect()
        }
        fn row(&self, i: usize) -> super::RowSpec {
            match self.model.entries(true).remove(i) {
                Entry::Row(r) => r,
                other => panic!("entry {i} is {other:?}"),
            }
        }
    }

    #[test]
    fn completed_rows_settle_then_move_to_group() {
        let mut h = Harness::new(&["a", "b"]);
        h.store.toggle(h.id(0)).unwrap();
        let [Effect::Settle(id, g)] = h.sync()[..] else {
            panic!("one settle")
        };
        assert_eq!(id, h.id(0));
        assert_eq!(h.rows(), ["a", "b"], "stays in place while settling");
        assert!(h.model.finish_settle(id, g));
        assert_eq!(h.rows(), ["b", "[done 1]", "a"]);
    }

    #[test]
    fn a_stale_settle_timer_does_nothing() {
        let mut h = Harness::new(&["a", "b"]);
        let a = h.id(0);
        h.store.toggle(a).unwrap();
        let [Effect::Settle(_, first)] = h.sync()[..] else {
            panic!()
        };
        h.store.toggle(a).unwrap(); // untick while settling
        assert!(h.sync().is_empty());
        assert!(!h.model.finish_settle(a, first), "unticked: stays put");
        h.store.toggle(a).unwrap(); // tick again
        let [Effect::Settle(_, second)] = h.sync()[..] else {
            panic!()
        };
        assert!(
            !h.model.finish_settle(a, first),
            "the old timer cannot move it early"
        );
        assert_eq!(h.rows(), ["a", "b"]);
        assert!(h.model.finish_settle(a, second));
        assert_eq!(h.rows(), ["b", "[done 1]", "a"]);
    }

    #[test]
    fn the_selection_never_points_at_a_hidden_row() {
        // "Đang làm": ticking the selected row hides it; the selection moves on.
        let mut h = Harness::new(&["a", "b", "c"]);
        h.model.set_filter(Filter::Active);
        h.model.select(h.id(1));
        h.store.toggle(h.id(1)).unwrap();
        h.sync();
        assert_eq!(h.model.selected, Some(h.id(2)));

        // Folding "Đã xong" with a finished row selected.
        let mut h = Harness::new(&["a", "b"]);
        h.store.toggle(h.id(1)).unwrap();
        let [Effect::Settle(id, g)] = h.sync()[..] else {
            panic!()
        };
        h.model.finish_settle(id, g);
        h.model.select(h.id(1));
        h.model.toggle_completed_group();
        assert_eq!(h.model.selected, Some(h.id(0)));
        assert_eq!(
            h.model.begin_edit(),
            Some("a".into()),
            "renames what is shown"
        );
    }

    #[test]
    fn leaving_rows_take_no_keys() {
        let mut h = Harness::new(&["a", "b"]);
        h.model.begin_delete(DeleteTarget::One(h.id(0))).unwrap();
        assert_eq!(h.model.navigable_ids(), vec![h.id(1)]);
        assert!(h.model.is_leaving(h.id(0)));
    }

    #[test]
    fn filters_without_grouping_do_not_settle() {
        let mut h = Harness::new(&["a"]);
        h.model.set_filter(Filter::Active);
        h.store.toggle(h.id(0)).unwrap();
        assert!(h.sync().is_empty());
        assert!(h.rows().is_empty());
    }

    #[test]
    fn collapsed_group_hides_rows_and_skips_navigation() {
        let mut h = Harness::new(&["a", "b"]);
        h.store.toggle(h.id(1)).unwrap();
        let [Effect::Settle(id, g)] = h.sync()[..] else {
            panic!()
        };
        h.model.finish_settle(id, g);
        h.model.toggle_completed_group();
        assert_eq!(h.rows(), ["a", "[done 1]"]);
        assert_eq!(h.model.navigable_ids(), vec![h.id(0)]);
    }

    #[test]
    fn actions_render_only_when_visible() {
        let mut h = Harness::new(&["a", "b"]);
        h.store.toggle_important(h.id(1)).unwrap();
        h.sync();
        h.model.hover(h.id(0), true);
        let (a, b) = (h.row(0), h.row(1));
        assert!(a.show_star && a.show_delete);
        assert!(b.show_star && !b.show_delete, "starred: star always shown");
        assert!(b.star_animation.is_some());
    }

    #[test]
    fn selection_shows_only_while_the_list_has_focus() {
        let mut h = Harness::new(&["a", "b"]);
        h.model.move_selection(1);
        assert_eq!(h.model.selected, Some(h.id(0)));
        let Entry::Row(r) = &h.model.entries(false)[0] else {
            panic!()
        };
        assert!(!r.selected);
        assert!(h.row(0).selected);
        h.model.move_selection(5);
        assert_eq!(h.model.selected, Some(h.id(1)), "clamped");
    }

    #[test]
    fn rename_edits_the_selected_row_and_validates() {
        let mut h = Harness::new(&["a", "b"]);
        assert_eq!(h.model.begin_edit(), None, "nothing selected");
        h.model.select(h.id(1));
        assert_eq!(h.model.begin_edit().as_deref(), Some("b"));
        let r = h.row(1);
        assert!(r.editing && !r.show_delete, "no actions while editing");
        assert!(!h.model.renamed(h.store.rename(h.id(1), " ")));
        assert_eq!(
            h.model.edit_error.as_deref(),
            Some("Hãy nhập nội dung công việc.")
        );
        assert!(h.model.renamed(h.store.rename(h.id(1), "b2")));
        h.sync();
        assert_eq!(h.model.editing, None);
        assert_eq!(h.rows(), ["a", "b2"]);
    }

    #[test]
    fn moving_or_filtering_cancels_editing() {
        let mut h = Harness::new(&["a", "b"]);
        h.model.select(h.id(0));
        h.model.begin_edit();
        h.model.move_selection(1);
        assert_eq!(h.model.editing, None);
        h.model.begin_edit();
        h.model.set_filter(Filter::Important);
        assert_eq!(h.model.editing, None);
    }

    #[test]
    fn delete_moves_selection_and_undo_restores() {
        let mut h = Harness::new(&["a", "b", "c"]);
        h.model.select(h.id(1));
        assert!(h.model.begin_delete(DeleteTarget::One(h.id(1))).is_some());
        assert!(
            h.model.begin_delete(DeleteTarget::One(h.id(1))).is_none(),
            "already leaving"
        );
        assert_eq!(h.model.selected, Some(h.id(2)));
        assert!(h.row(1).leaving);

        let removal = h.store.remove(h.id(1)).unwrap();
        h.sync();
        let toast = h.model.deleted(removal);
        assert_eq!(h.model.toast.as_ref().unwrap().message, "Đã xoá “b”");
        assert_eq!(h.rows(), ["a", "c"]);

        h.store.restore(&h.model.take_undo().unwrap()).unwrap();
        h.sync();
        assert_eq!(h.rows(), ["a", "b", "c"]);
        assert!(!h.model.dismiss_toast(toast), "undo already closed it");
    }

    #[test]
    fn failed_saves_bring_rows_back_and_keep_undo() {
        let disk = TodoError::Storage("disk full".into());
        let mut h = Harness::new(&["a", "b"]);
        h.store.toggle(h.id(0)).unwrap();
        h.sync();

        // Delete animated out, then the save failed: the row is back, the toast says why.
        let b = h.id(1);
        let ids = h.model.begin_delete(DeleteTarget::One(b)).unwrap();
        assert!(h.model.is_leaving(b));
        h.model.delete_failed(&ids, &disk);
        assert!(!h.model.is_leaving(b), "the row that left is back");
        let toast = h.model.toast.as_ref().unwrap();
        assert_eq!(toast.message, super::STORAGE_ERROR);
        assert!(toast.problem && toast.removal.is_none());

        let ids = h.model.begin_delete(DeleteTarget::Completed).unwrap();
        h.model.delete_failed(&ids, &disk);
        assert!(
            h.model.begin_delete(DeleteTarget::Completed).is_some(),
            "nothing is stuck leaving"
        );

        // Undo that could not be saved keeps its token for another try.
        let removal = h.store.remove(h.id(1)).unwrap();
        h.sync();
        h.model.deleted(removal);
        let removal = h.model.take_undo().unwrap();
        h.model.undo_failed(removal, &disk);
        assert!(h.model.take_undo().is_some());
    }

    #[test]
    fn clearing_completed_skips_rows_that_leave_together() {
        let mut h = Harness::new(&["a", "b", "c"]);
        for i in [0, 1] {
            h.store.toggle(h.id(i)).unwrap();
        }
        h.sync();
        h.model.set_filter(Filter::Completed);
        h.model.select(h.id(0));
        assert!(h.model.begin_delete(DeleteTarget::Completed).is_some());
        assert_eq!(h.model.selected, None, "every visible row leaves");
    }

    #[test]
    fn add_errors_are_localized_and_adding_switches_filter() {
        let mut h = Harness::new(&[]);
        assert!(!h.model.added(h.store.add("  ")));
        assert_eq!(
            h.model.error.as_deref(),
            Some("Hãy nhập nội dung công việc.")
        );
        h.model.set_filter(Filter::Completed);
        assert!(h.model.added(h.store.add("x")));
        assert_eq!(h.model.filter, Filter::All, "new item would be invisible");
        assert!(h.model.error.is_none());
    }

    #[test]
    fn header_copy_and_progress() {
        let mut h = Harness::new(&["a", "b"]);
        assert_eq!(h.model.header().subtitle, "Còn 2 việc");
        assert_eq!(
            h.model.header().progress_tween.1,
            0,
            "no animation on first frame"
        );
        h.store.toggle(h.id(0)).unwrap();
        h.sync();
        let header = h.model.header();
        assert_eq!(header.progress, Some(0.5));
        assert_eq!(header.progress_tween.0, 0.);
        assert_eq!(header.subtitle, "Còn 1 việc · xong 1");
        let empty = Harness::new(&[]).model.header();
        assert_eq!(
            (empty.subtitle.as_str(), empty.progress),
            ("Chưa có việc nào", None)
        );
    }

    #[test]
    fn reveal_switches_list_and_unfolds_done_group() {
        let mut h = Harness::new(&["a", "b"]);
        h.store.toggle(h.id(1)).unwrap();
        let [Effect::Settle(id, g)] = h.sync()[..] else {
            panic!()
        };
        h.model.finish_settle(id, g);
        h.model.set_filter(Filter::Active);
        h.model.toggle_completed_group();
        assert!(h.model.reveal(h.id(1)));
        assert_eq!(h.model.filter, Filter::All, "Đang làm hides a done task");
        assert!(h.model.show_completed);
        assert_eq!(h.model.selected, Some(h.id(1)));
        assert!(!h.model.reveal(9999));
    }

    #[test]
    fn celebrates_only_when_everything_is_done() {
        let mut h = Harness::new(&["a"]);
        h.model.set_filter(Filter::Active);
        assert!(!h.model.celebrates(), "open work left");
        h.store.toggle(h.id(0)).unwrap();
        h.sync();
        assert!(h.model.celebrates());
        assert_eq!(h.model.header().subtitle, "Xong cả 1 việc");
        let mut empty = Harness::new(&[]);
        empty.model.set_filter(Filter::Active);
        assert!(!empty.model.celebrates(), "nothing was ever done");
    }

    #[test]
    fn manual_diffs_animate_entries() {
        let store = TodoStore::new();
        let todo = store.add("a").unwrap();
        let mut model = TodoModel::new(Vector::new());
        model.apply_batch(vec![VectorDiff::PushBack { value: todo }]);
        let Entry::Row(r) = &model.entries(false)[0] else {
            panic!()
        };
        assert!(r.enter.is_some());
    }
}
