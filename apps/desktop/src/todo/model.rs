//! Todo screen state and every decision the screen makes, with no GPUI types.
//!
//! The view (`view.rs`) owns timers and the window; it calls into this model and renders
//! what `header()`, `entries()` and `footer()` return. Everything here is unit-tested
//! below, so behaviour changes are caught by `cargo test -p app_desktop`, not by eye.

use std::collections::{HashMap, HashSet};

use app_core::{Removal, Todo, TodoError, TodoId, Vector, VectorDiff};
use chrono::{Datelike, NaiveDate};

// ---------------------------------------------------------------------------------------
// Filters (smart lists) — display only, see spec/screens/todo-list.md
// ---------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
            Self::All => ("Chưa có công việc nào", "Thêm việc đầu tiên ở ô phía trên."),
            Self::Active => ("Không còn việc nào", "Bạn đã hoàn thành tất cả. Tuyệt vời!"),
            Self::Important => (
                "Chưa có việc quan trọng",
                "Gắn sao cho một việc để thấy nó ở đây.",
            ),
            Self::Completed => ("Chưa xong việc nào", "Tick vào vòng tròn khi bạn làm xong."),
        }
    }
}

// ---------------------------------------------------------------------------------------
// What the view renders
// ---------------------------------------------------------------------------------------

pub struct Header {
    pub date: String,
    pub title: &'static str,
    pub subtitle: String,
    pub progress: f32,
    /// (from, generation): animate the bar from `from`; generation 0 = no animation.
    pub progress_tween: (f32, u64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct RowSpec {
    pub todo: Todo,
    /// Divider above the row (every row but the first in the card).
    pub divider: bool,
    pub selected: bool,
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
    /// "ĐÃ XONG · n", collapsible.
    CompletedGroup {
        count: usize,
        open: bool,
        divider: bool,
    },
}

pub struct Footer {
    pub summary: String,
    pub can_clear: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeleteTarget {
    One(TodoId),
    Completed,
}

/// Work the view must schedule (the model has no clock).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Call `finish_settle(id)` after `motion::SETTLE` — the row stays put so the user
    /// sees the checkbox animation before it moves into the "Đã xong" group.
    Settle(TodoId),
}

pub struct Toast {
    pub id: u64,
    pub message: String,
    pub removal: Option<Removal>,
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
    today: NaiveDate,
    pub filter: Filter,
    pub error: Option<String>,
    pub selected: Option<TodoId>,
    pub hovered: Option<TodoId>,
    /// Focus-visible: selection is drawn only after keyboard use.
    pub keyboard_nav: bool,
    pub show_completed: bool,
    pub toast: Option<Toast>,
    /// Replays the list crossfade / empty-state entrance on filter change (0 = never).
    pub filter_generation: u64,

    motion: HashMap<TodoId, RowMotion>,
    leaving: HashSet<TodoId>,
    settling: HashSet<TodoId>,
    progress_tween: (f32, u64),
    next_generation: u64,
}

impl TodoModel {
    pub fn new(items: Vector<Todo>, today: NaiveDate) -> Self {
        Self {
            items,
            today,
            filter: Filter::All,
            error: None,
            selected: None,
            hovered: None,
            keyboard_nav: false,
            show_completed: true,
            toast: None,
            filter_generation: 0,
            motion: HashMap::new(),
            leaving: HashSet::new(),
            settling: HashSet::new(),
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
                                self.settling.insert(value.id);
                                effects.push(Effect::Settle(value.id));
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
        self.settling.retain(|id| present.contains(id));
        self.hovered = self.hovered.filter(|id| present.contains(id));
        self.selected = self.selected.filter(|id| present.contains(id));

        let after = progress_of(&self.items);
        if (after - before).abs() > f32::EPSILON {
            self.progress_tween = (before, self.bump());
        }
        effects
    }

    /// The settle delay is over: the row moves to the completed group, entering there.
    pub fn finish_settle(&mut self, id: TodoId) -> bool {
        let moved = self.settling.remove(&id);
        if moved {
            let g = self.bump();
            self.motion.insert(id, RowMotion::Enter(g));
        }
        moved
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
        }
    }

    pub fn hover(&mut self, id: TodoId, hovered: bool) {
        if hovered {
            self.hovered = Some(id);
        } else if self.hovered == Some(id) {
            self.hovered = None;
        }
    }

    /// Starts the exit animation. Returns false when there is nothing to delete or the
    /// rows are already leaving. The view commits to the core after the animation.
    pub fn begin_delete(&mut self, target: DeleteTarget) -> bool {
        let ids: Vec<TodoId> = match target {
            DeleteTarget::One(id) => vec![id],
            DeleteTarget::Completed => self.items.iter().filter(|t| t.done).map(|t| t.id).collect(),
        };
        if ids.is_empty() || ids.iter().any(|id| self.leaving.contains(id)) {
            return false;
        }
        if let Some(sel) = self.selected
            && ids.contains(&sel)
        {
            self.selected = self.neighbor_of(sel);
        }
        self.leaving.extend(ids);
        true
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
        self.show_toast(message, Some(removal))
    }

    pub fn show_toast(&mut self, message: String, removal: Option<Removal>) -> u64 {
        let id = self.bump();
        self.toast = Some(Toast {
            id,
            message,
            removal,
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

    // -- keyboard ----------------------------------------------------------------------------

    /// Rows the keyboard moves through, in display order.
    pub fn navigable_ids(&self) -> Vec<TodoId> {
        let (open, done) = self.partition();
        let mut ids: Vec<TodoId> = open.iter().map(|t| t.id).collect();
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

    pub fn move_selection(&mut self, delta: isize) {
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
    }

    /// Focus moved to the list from the keyboard: select the first row if none.
    pub fn focus_list(&mut self) {
        self.keyboard_nav = true;
        if self.selected.is_none() {
            self.selected = self.navigable_ids().first().copied();
        }
    }

    // -- render data -------------------------------------------------------------------------

    pub fn count(&self, filter: Filter) -> usize {
        self.items.iter().filter(|t| filter.matches(t)).count()
    }

    /// Visible items split into (open, finished) for the current filter. Settling rows
    /// stay with the open ones until `finish_settle`.
    fn partition(&self) -> (Vec<Todo>, Vec<Todo>) {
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

    pub fn header(&self) -> Header {
        let done = self.count(Filter::Completed);
        let remaining = self.items.len() - done;
        Header {
            date: vietnamese_date(self.today),
            title: self.filter.label(),
            subtitle: format!("{remaining} việc còn lại · {done} đã xong"),
            progress: progress_of(&self.items),
            progress_tween: self.progress_tween,
        }
    }

    /// Card content in display order. `list_focused`: the list has keyboard focus.
    pub fn entries(&self, list_focused: bool) -> Vec<Entry> {
        let (open, done) = self.partition();
        let grouped = self.filter.groups_completed() && !done.is_empty();
        let show_selection = list_focused && self.keyboard_nav;
        let mut out = Vec::new();
        let row = |todo: Todo, out: &mut Vec<Entry>| {
            let id = todo.id;
            let selected = show_selection && self.selected == Some(id);
            let hovered = self.hovered == Some(id);
            let m = self.motion.get(&id).copied();
            out.push(Entry::Row(RowSpec {
                divider: !out.is_empty(),
                selected,
                // Hidden actions are not rendered at all (no invisible click targets).
                show_star: todo.important || hovered || selected,
                show_delete: hovered || selected,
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
                divider: !out.is_empty(),
            });
        }
        if !grouped || self.show_completed {
            for t in done {
                row(t, &mut out);
            }
        }
        out
    }

    pub fn footer(&self) -> Footer {
        let visible = self.items.iter().filter(|t| self.filter.matches(t)).count();
        Footer {
            summary: format!("{visible} công việc"),
            can_clear: self.count(Filter::Completed) > 0,
        }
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

fn localize_error(err: &TodoError) -> String {
    match err {
        TodoError::EmptyTitle => "Hãy nhập nội dung công việc.".into(),
        TodoError::TitleTooLong { max } => format!("Nội dung quá dài (tối đa {max} ký tự)."),
        TodoError::NotFound(_) => "Công việc này không còn tồn tại.".into(),
    }
}

pub fn vietnamese_date(date: NaiveDate) -> String {
    const WEEKDAYS: [&str; 7] = [
        "Thứ hai",
        "Thứ ba",
        "Thứ tư",
        "Thứ năm",
        "Thứ sáu",
        "Thứ bảy",
        "Chủ nhật",
    ];
    format!(
        "{}, {} tháng {}",
        WEEKDAYS[date.weekday().num_days_from_monday() as usize],
        date.day(),
        date.month()
    )
}

#[cfg(test)]
mod tests {
    use super::{DeleteTarget, Effect, Entry, Filter, TodoModel, vietnamese_date};
    use app_core::{TodoStore, Vector, VectorDiff};
    use chrono::NaiveDate;
    use futures_util::StreamExt;

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, 26).unwrap()
    }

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
                model: TodoModel::new(items, today()),
                stream,
            }
        }
        /// Applies every pending batch; returns the effects.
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
    }

    use futures_util::FutureExt as _;

    #[test]
    fn date_is_vietnamese() {
        assert_eq!(vietnamese_date(today()), "Thứ năm, 26 tháng 11");
    }

    #[test]
    fn completed_rows_settle_then_move_to_group() {
        let mut h = Harness::new(&["a", "b"]);
        h.store.toggle(h.id(0)).unwrap();
        let effects = h.sync();
        assert_eq!(effects, vec![Effect::Settle(h.id(0))]);
        assert_eq!(h.rows(), ["a", "b"], "stays in place while settling");
        assert!(h.model.finish_settle(h.id(0)));
        assert_eq!(h.rows(), ["b", "[done 1]", "a"]);
    }

    #[test]
    fn filters_without_grouping_do_not_settle() {
        let mut h = Harness::new(&["a"]);
        h.model.set_filter(Filter::Active);
        h.store.toggle(h.id(0)).unwrap();
        assert!(h.sync().is_empty());
        assert!(h.rows().is_empty());
        assert_eq!(h.model.filter.empty_copy().0, "Không còn việc nào");
    }

    #[test]
    fn collapsed_group_hides_rows_and_skips_navigation() {
        let mut h = Harness::new(&["a", "b"]);
        h.store.toggle(h.id(1)).unwrap();
        h.sync();
        h.model.finish_settle(h.id(1));
        h.model.show_completed = false;
        assert_eq!(h.rows(), ["a", "[done 1]"]);
        assert_eq!(h.model.navigable_ids(), vec![h.id(0)]);
    }

    #[test]
    fn dividers_on_every_entry_but_the_first() {
        let h = Harness::new(&["a", "b", "c"]);
        let dividers: Vec<bool> = h
            .model
            .entries(false)
            .iter()
            .map(|e| match e {
                Entry::Row(r) => r.divider,
                Entry::CompletedGroup { divider, .. } => *divider,
            })
            .collect();
        assert_eq!(dividers, [false, true, true]);
    }

    #[test]
    fn actions_render_only_when_visible() {
        let mut h = Harness::new(&["a", "b"]);
        h.store.toggle_important(h.id(1)).unwrap();
        h.sync();
        h.model.hover(h.id(0), true);
        let Entry::Row(a) = &h.model.entries(false)[0] else {
            panic!()
        };
        let Entry::Row(b) = &h.model.entries(false)[1] else {
            panic!()
        };
        assert!(a.show_star && a.show_delete);
        assert!(b.show_star && !b.show_delete, "starred: star always shown");
        assert!(b.star_animation.is_some());
    }

    #[test]
    fn selection_is_drawn_only_after_keyboard_use() {
        let mut h = Harness::new(&["a", "b"]);
        h.model.selected = Some(h.id(0));
        let Entry::Row(r) = &h.model.entries(true)[0] else {
            panic!()
        };
        assert!(!r.selected);
        h.model.move_selection(1);
        let Entry::Row(r) = &h.model.entries(true)[1] else {
            panic!()
        };
        assert!(r.selected);
        h.model.move_selection(5);
        assert_eq!(h.model.selected, Some(h.id(1)), "clamped");
    }

    #[test]
    fn delete_moves_selection_and_undo_restores() {
        let mut h = Harness::new(&["a", "b", "c"]);
        h.model.selected = Some(h.id(1));
        assert!(h.model.begin_delete(DeleteTarget::One(h.id(1))));
        assert!(
            !h.model.begin_delete(DeleteTarget::One(h.id(1))),
            "already leaving"
        );
        assert_eq!(h.model.selected, Some(h.id(2)));
        let Entry::Row(r) = &h.model.entries(false)[1] else {
            panic!()
        };
        assert!(r.leaving);

        let removal = h.store.remove(h.id(1)).unwrap();
        h.sync();
        let toast = h.model.deleted(removal);
        assert_eq!(h.model.toast.as_ref().unwrap().message, "Đã xoá “b”");
        assert_eq!(h.rows(), ["a", "c"]);

        h.store.restore(h.model.take_undo().unwrap());
        h.sync();
        assert_eq!(h.rows(), ["a", "b", "c"]);
        assert!(!h.model.dismiss_toast(toast), "undo already closed it");
    }

    #[test]
    fn clear_completed_needs_done_items() {
        let mut h = Harness::new(&["a"]);
        assert!(!h.model.begin_delete(DeleteTarget::Completed));
        assert!(!h.model.footer().can_clear);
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
    fn progress_tweens_from_previous_value() {
        let mut h = Harness::new(&["a", "b"]);
        assert_eq!(
            h.model.header().progress_tween.1,
            0,
            "no animation on first frame"
        );
        h.store.toggle(h.id(0)).unwrap();
        h.sync();
        let header = h.model.header();
        assert_eq!(header.progress, 0.5);
        assert_eq!(header.progress_tween.0, 0.);
        assert_eq!(header.subtitle, "1 việc còn lại · 1 đã xong");
    }

    #[test]
    fn manual_diffs_animate_entries() {
        let store = TodoStore::new();
        let todo = store.add("a").unwrap();
        let mut model = TodoModel::new(Vector::new(), today());
        model.apply_batch(vec![VectorDiff::PushBack { value: todo }]);
        let Entry::Row(r) = &model.entries(false)[0] else {
            panic!()
        };
        assert!(r.enter.is_some());
    }
}
