//! Example feature: a todo list.
//!
//! Replace or extend this with your own domain. Keep the shape:
//! `Store` (owns state) -> `subscribe()` (snapshot + diff stream) -> mutations return `Result`.
//!
//! Every change is one transaction: subscribers receive it as one batch of diffs. A store
//! opened with [`TodoStore::open`] saves the transaction through a [`TodoStorage`] *before*
//! committing it; a failed save returns [`TodoError::Storage`] and drops the transaction, so
//! the list and its subscribers never see unsaved state.

use std::sync::Mutex;

use eyeball_im::{
    ObservableVector, ObservableVectorTransaction, Vector, VectorSubscriberBatchedStream,
};

use crate::storage::TodoStorage;

pub type TodoId = u64;

/// A single todo item. Cheap to clone; UIs receive copies, never references.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Todo {
    pub id: TodoId,
    pub title: String,
    pub done: bool,
    /// Starred by the user; shown in the "Important" smart list.
    pub important: bool,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum TodoError {
    #[error("title must not be empty")]
    EmptyTitle,
    #[error("title is too long (max {max} characters)")]
    TitleTooLong { max: usize },
    #[error("todo {0} not found")]
    NotFound(TodoId),
    #[error("storage: {0}")]
    Storage(String),
}

/// Stream of diff batches. Each item is applied in order on top of the snapshot
/// returned alongside it by [`TodoStore::subscribe`].
pub type TodoStream = VectorSubscriberBatchedStream<Todo>;

pub const MAX_TITLE_LEN: usize = 200;

/// One rule for every title, whether added or renamed.
fn validate_title(title: &str) -> Result<&str, TodoError> {
    let title = title.trim();
    if title.is_empty() {
        return Err(TodoError::EmptyTitle);
    }
    if title.chars().count() > MAX_TITLE_LEN {
        return Err(TodoError::TitleTooLong { max: MAX_TITLE_LEN });
    }
    Ok(title)
}

/// Owns the todo list. Thread-safe; share it with `Arc<TodoStore>`.
pub struct TodoStore {
    inner: Mutex<Inner>,
}

struct Inner {
    items: ObservableVector<Todo>,
    next_id: TodoId,
    storage: Option<Box<dyn TodoStorage>>,
}

impl Default for TodoStore {
    fn default() -> Self {
        Self::new()
    }
}

impl TodoStore {
    /// An in-memory store: nothing is saved. For tests, previews and scenarios.
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(Inner {
                items: ObservableVector::new(),
                next_id: 1,
                storage: None,
            }),
        }
    }

    /// Loads the saved list and saves every later change through `storage`.
    ///
    /// A file that cannot be read (corrupt, newer format) is an error, never silently
    /// replaced: the caller decides what to tell the user.
    pub fn open(storage: impl TodoStorage + 'static) -> Result<Self, TodoError> {
        let saved = storage.load().map_err(|e| TodoError::Storage(e.0))?;
        Ok(Self {
            inner: Mutex::new(Inner {
                items: ObservableVector::from(saved.todos.into_iter().collect::<Vector<_>>()),
                next_id: saved.next_id,
                storage: Some(Box::new(storage)),
            }),
        })
    }

    /// Returns the current items and a stream of subsequent changes.
    ///
    /// Snapshot and stream are taken under the same lock, so no update can be lost
    /// or applied twice between them.
    pub fn subscribe(&self) -> (Vector<Todo>, TodoStream) {
        let inner = self.inner.lock().unwrap();
        inner.items.subscribe().into_values_and_batched_stream()
    }

    /// Current items (snapshot only).
    pub fn items(&self) -> Vector<Todo> {
        self.inner.lock().unwrap().items.clone()
    }

    pub fn remaining_count(&self) -> usize {
        self.inner
            .lock()
            .unwrap()
            .items
            .iter()
            .filter(|t| !t.done)
            .count()
    }

    pub fn add(&self, title: &str) -> Result<Todo, TodoError> {
        let title = validate_title(title)?;
        let mut inner = self.inner.lock().unwrap();
        let todo = Todo {
            id: inner.next_id,
            title: title.to_owned(),
            done: false,
            important: false,
        };
        let next_id = todo.id + 1;
        inner.commit(next_id, |list| list.push_back(todo.clone()))?;
        Ok(todo)
    }

    /// Adds several items as one change: all titles are validated first, then one save
    /// and one batch for subscribers. All or nothing.
    pub fn add_many(&self, titles: &[&str]) -> Result<Vec<Todo>, TodoError> {
        let titles = titles
            .iter()
            .map(|t| validate_title(t))
            .collect::<Result<Vec<_>, _>>()?;
        let mut inner = self.inner.lock().unwrap();
        let first = inner.next_id;
        let todos: Vec<Todo> = (first..)
            .zip(titles)
            .map(|(id, title)| Todo {
                id,
                title: title.to_owned(),
                done: false,
                important: false,
            })
            .collect();
        let next_id = first + todos.len() as TodoId;
        inner.commit(next_id, |list| {
            for todo in &todos {
                list.push_back(todo.clone());
            }
        })?;
        Ok(todos)
    }

    pub fn toggle(&self, id: TodoId) -> Result<Todo, TodoError> {
        let mut inner = self.inner.lock().unwrap();
        let index = inner.index_of(id)?;
        let mut todo = inner.items[index].clone();
        todo.done = !todo.done;
        inner.update(|list| {
            list.set(index, todo.clone());
        })?;
        Ok(todo)
    }

    pub fn toggle_important(&self, id: TodoId) -> Result<Todo, TodoError> {
        let mut inner = self.inner.lock().unwrap();
        let index = inner.index_of(id)?;
        let mut todo = inner.items[index].clone();
        todo.important = !todo.important;
        inner.update(|list| {
            list.set(index, todo.clone());
        })?;
        Ok(todo)
    }

    pub fn rename(&self, id: TodoId, title: &str) -> Result<Todo, TodoError> {
        let title = validate_title(title)?;
        let mut inner = self.inner.lock().unwrap();
        let index = inner.index_of(id)?;
        let mut todo = inner.items[index].clone();
        if todo.title == title {
            return Ok(todo); // nothing to save (leaving the editor unchanged is common)
        }
        todo.title = title.to_owned();
        inner.update(|list| {
            list.set(index, todo.clone());
        })?;
        Ok(todo)
    }

    /// Removes an item. Keep the returned [`Removal`] to offer "Undo" via [`Self::restore`].
    pub fn remove(&self, id: TodoId) -> Result<Removal, TodoError> {
        let mut inner = self.inner.lock().unwrap();
        let index = inner.index_of(id)?;
        let todo = inner.items[index].clone();
        inner.update(|list| {
            list.remove(index);
        })?;
        Ok(Removal {
            entries: vec![(index, todo)],
        })
    }

    /// Removes the given items (ids no longer present are skipped), in one change.
    /// Use it when the user picked the items earlier, e.g. before an exit animation.
    pub fn remove_many(&self, ids: &[TodoId]) -> Result<Removal, TodoError> {
        let mut inner = self.inner.lock().unwrap();
        inner.remove_where(|t| ids.contains(&t.id))
    }

    /// Removes all completed items, in one change. `removal.len()` is how many.
    pub fn clear_completed(&self) -> Result<Removal, TodoError> {
        let mut inner = self.inner.lock().unwrap();
        inner.remove_where(|t| t.done)
    }

    /// Undoes a removal: puts items back at their original positions (clamped to the
    /// current length). Items whose id is already present are skipped, so calling it
    /// twice is harmless. Takes a reference so a failed save can be retried.
    pub fn restore(&self, removal: &Removal) -> Result<(), TodoError> {
        let mut inner = self.inner.lock().unwrap();
        let mut len = inner.items.len();
        let mut plan = Vec::new();
        for (index, todo) in &removal.entries {
            if inner.index_of(todo.id).is_ok() {
                continue;
            }
            plan.push(((*index).min(len), todo.clone()));
            len += 1;
        }
        if plan.is_empty() {
            return Ok(());
        }
        inner.update(|list| {
            for (index, todo) in &plan {
                list.insert(*index, todo.clone());
            }
        })
    }
}

/// Items taken out of the list by [`TodoStore::remove`] / [`TodoStore::clear_completed`],
/// with their original indices (ascending). Pass to [`TodoStore::restore`] to undo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Removal {
    entries: Vec<(usize, Todo)>,
}

impl Removal {
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn todos(&self) -> impl Iterator<Item = &Todo> {
        self.entries.iter().map(|(_, t)| t)
    }
}

type Transaction<'a> = ObservableVectorTransaction<'a, Todo>;

impl Inner {
    /// Makes `change` in one transaction, saves the result, then commits it (one batch for
    /// subscribers). If saving fails the transaction is dropped: nothing changes.
    fn commit(
        &mut self,
        next_id: TodoId,
        change: impl FnOnce(&mut Transaction<'_>),
    ) -> Result<(), TodoError> {
        let mut tx = self.items.transaction();
        change(&mut tx);
        if let Some(storage) = &self.storage {
            storage
                .save(&tx, next_id)
                .map_err(|e| TodoError::Storage(e.0))?;
        }
        tx.commit();
        self.next_id = next_id;
        Ok(())
    }

    /// A change that hands out no new id.
    fn update(&mut self, change: impl FnOnce(&mut Transaction<'_>)) -> Result<(), TodoError> {
        self.commit(self.next_id, change)
    }

    fn remove_where(&mut self, pick: impl Fn(&Todo) -> bool) -> Result<Removal, TodoError> {
        // Ascending index order, required by `restore`.
        let entries: Vec<(usize, Todo)> = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, t)| pick(t))
            .map(|(i, t)| (i, t.clone()))
            .collect();
        if !entries.is_empty() {
            self.update(|list| {
                // Backwards so indices stay valid.
                for (index, _) in entries.iter().rev() {
                    list.remove(*index);
                }
            })?;
        }
        Ok(Removal { entries })
    }

    fn index_of(&self, id: TodoId) -> Result<usize, TodoError> {
        self.items
            .iter()
            .position(|t| t.id == id)
            .ok_or(TodoError::NotFound(id))
    }
}

#[cfg(test)]
mod tests {
    use eyeball_im::VectorDiff;
    use futures_util::{FutureExt, StreamExt};

    use super::*;

    #[test]
    fn add_validates_title() {
        let store = TodoStore::new();
        assert_eq!(store.add("   "), Err(TodoError::EmptyTitle));
        let long = "x".repeat(MAX_TITLE_LEN + 1);
        let id = store.add("ok").unwrap().id;
        assert_eq!(
            store.rename(id, &long),
            Err(TodoError::TitleTooLong { max: MAX_TITLE_LEN })
        );
        assert_eq!(
            store.add(&long),
            Err(TodoError::TitleTooLong { max: MAX_TITLE_LEN })
        );
        assert_eq!(store.add("  Buy milk ").unwrap().title, "Buy milk");
    }

    #[test]
    fn toggle_remove_and_clear_completed() {
        let store = TodoStore::new();
        let a = store.add("a").unwrap();
        let b = store.add("b").unwrap();
        store.add("c").unwrap();
        assert!(store.toggle(a.id).unwrap().done);
        assert!(store.toggle_important(a.id).unwrap().important);
        store.toggle(b.id).unwrap();
        assert_eq!(store.remaining_count(), 1);
        assert_eq!(store.clear_completed().unwrap().len(), 2);
        assert_eq!(store.items().len(), 1);
        assert_eq!(store.remove(999).unwrap_err(), TodoError::NotFound(999));
    }

    #[test]
    fn restore_puts_items_back_in_place() {
        let store = TodoStore::new();
        let a = store.add("a").unwrap();
        let b = store.add("b").unwrap();
        let c = store.add("c").unwrap();
        let before = store.items();

        let removal = store.remove(b.id).unwrap();
        store.restore(&removal).unwrap();
        assert_eq!(store.items(), before);
        store.restore(&removal).unwrap(); // idempotent
        assert_eq!(store.items(), before);

        store.toggle(a.id).unwrap();
        store.toggle(c.id).unwrap();
        let before = store.items();
        let cleared = store.clear_completed().unwrap();
        assert_eq!(store.items().len(), 1);
        store.restore(&cleared).unwrap();
        assert_eq!(store.items(), before);
    }

    #[tokio::test]
    async fn subscribe_emits_snapshot_then_diffs() {
        let store = TodoStore::new();
        store.add("first").unwrap();

        let (snapshot, mut stream) = store.subscribe();
        assert_eq!(snapshot.len(), 1);

        let second = store.add("second").unwrap();
        let batch = stream.next().await.unwrap();
        assert_eq!(
            batch,
            vec![VectorDiff::PushBack {
                value: second.clone()
            }]
        );

        let toggled = store.toggle(second.id).unwrap();
        let batch = stream.next().await.unwrap();
        assert_eq!(
            batch,
            vec![VectorDiff::Set {
                index: 1,
                value: toggled
            }]
        );
    }

    #[tokio::test]
    async fn applying_diffs_reproduces_state() {
        let store = TodoStore::new();
        let (mut mirror, mut stream) = store.subscribe();
        let a = store.add("a").unwrap();
        store.add("b").unwrap();
        store.toggle(a.id).unwrap();
        store.clear_completed().unwrap();

        // Drain everything that is ready.
        while let Some(Some(batch)) = stream.next().now_or_never() {
            for diff in batch {
                diff.apply(&mut mirror);
            }
        }
        assert_eq!(mirror, store.items());
    }

    // -- persistence ----------------------------------------------------------------------

    use crate::storage::{JsonFile, tests::Shared, tests::temp_file};

    #[test]
    fn reopening_restores_items_and_ids_continue() {
        let storage = Shared::default();
        let store = TodoStore::open(storage.clone()).unwrap();
        let a = store.add("a").unwrap();
        store.add("b").unwrap();
        store.toggle(a.id).unwrap();
        store.rename(a.id, "a2").unwrap();
        let removal = store.clear_completed().unwrap();
        store.restore(&removal).unwrap();
        let before = store.items();
        drop(store);

        let store = TodoStore::open(storage.clone()).unwrap();
        assert_eq!(store.items(), before);

        // Delete the newest item, restart: its id is not handed out again.
        let c = store.add("c").unwrap();
        assert_eq!(c.id, 3);
        store.remove(c.id).unwrap();
        drop(store);
        let store = TodoStore::open(storage).unwrap();
        assert_eq!(
            store.add("d").unwrap().id,
            4,
            "ids never repeat after a restart"
        );
    }

    #[tokio::test]
    async fn a_change_reaches_subscribers_as_one_batch() {
        // Before transactions, each removal was its own message: past the stream's buffer
        // (16) subscribers got a Reset instead of diffs, and could see half a change.
        let store = TodoStore::new();
        for i in 0..20 {
            let t = store.add(&format!("t{i}")).unwrap();
            store.toggle(t.id).unwrap();
        }
        let (_, mut stream) = store.subscribe();
        let removal = store.clear_completed().unwrap();
        assert_eq!(removal.len(), 20);
        let batch = stream.next().await.unwrap();
        assert_eq!(batch.len(), 20);
        assert!(batch.iter().all(|d| matches!(d, VectorDiff::Remove { .. })));
        assert!(
            stream.next().now_or_never().is_none(),
            "nothing else was sent"
        );

        store.restore(&removal).unwrap();
        let batch = stream.next().await.unwrap();
        assert_eq!(batch.len(), 20);
    }

    #[test]
    fn renaming_to_the_same_title_saves_nothing() {
        let storage = Shared::default();
        let store = TodoStore::open(storage.clone()).unwrap();
        let a = store.add("a").unwrap();
        *storage.fail.lock().unwrap() = true; // any save would now fail
        assert_eq!(store.rename(a.id, " a ").unwrap().title, "a");
    }

    #[test]
    fn add_many_is_all_or_nothing() {
        let store = TodoStore::new();
        assert_eq!(store.add_many(&["a", " "]), Err(TodoError::EmptyTitle));
        assert!(
            store.items().is_empty(),
            "nothing added when one title is invalid"
        );
        let added = store.add_many(&["a", "b"]).unwrap();
        assert_eq!(added.iter().map(|t| t.id).collect::<Vec<_>>(), [1, 2]);
        assert_eq!(store.add("c").unwrap().id, 3);
    }

    #[test]
    fn remove_many_takes_exactly_the_given_ids() {
        let store = TodoStore::new();
        let ids: Vec<_> = ["a", "b", "c"]
            .iter()
            .map(|t| store.add(t).unwrap().id)
            .collect();
        store.toggle(ids[2]).unwrap(); // done, but not picked
        let removal = store.remove_many(&[ids[0], 999]).unwrap();
        assert_eq!(removal.len(), 1, "unknown ids are skipped");
        assert_eq!(store.items().len(), 2);
        assert!(store.items().iter().any(|t| t.id == ids[2]));
    }

    #[tokio::test]
    async fn failed_save_changes_nothing() {
        let storage = Shared::default();
        let store = TodoStore::open(storage.clone()).unwrap();
        let a = store.add("a").unwrap();
        let (_, mut stream) = store.subscribe();
        let before = store.items();

        *storage.fail.lock().unwrap() = true;
        assert!(matches!(store.add("b"), Err(TodoError::Storage(_))));
        assert!(matches!(store.toggle(a.id), Err(TodoError::Storage(_))));
        assert!(matches!(store.remove(a.id), Err(TodoError::Storage(_))));
        assert_eq!(store.items(), before, "list unchanged");
        assert!(
            stream.next().now_or_never().is_none(),
            "no diff was emitted"
        );

        *storage.fail.lock().unwrap() = false;
        assert_eq!(
            store.add("b").unwrap().id,
            2,
            "a failed add does not burn an id"
        );
    }

    #[test]
    fn json_file_end_to_end() {
        let path = temp_file("todos.json");
        let store = TodoStore::open(JsonFile::new(&path)).unwrap();
        store.add("Mua sữa").unwrap();
        store.toggle_important(1).unwrap();
        drop(store);

        let store = TodoStore::open(JsonFile::new(&path)).unwrap();
        assert_eq!(store.items()[0].title, "Mua sữa");
        assert!(store.items()[0].important);

        std::fs::write(&path, "garbage").unwrap();
        assert!(matches!(
            TodoStore::open(JsonFile::new(&path)),
            Err(TodoError::Storage(_))
        ));
    }
}
