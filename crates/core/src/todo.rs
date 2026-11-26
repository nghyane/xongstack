//! Example feature: a todo list.
//!
//! Replace or extend this with your own domain. Keep the shape:
//! `Store` (owns state) -> `subscribe()` (snapshot + diff stream) -> mutations return `Result`.

use std::sync::Mutex;

use eyeball_im::{ObservableVector, Vector, VectorSubscriberBatchedStream};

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
}

/// Stream of diff batches. Each item is applied in order on top of the snapshot
/// returned alongside it by [`TodoStore::subscribe`].
pub type TodoStream = VectorSubscriberBatchedStream<Todo>;

pub const MAX_TITLE_LEN: usize = 200;

/// Owns the todo list. Thread-safe; share it with `Arc<TodoStore>`.
pub struct TodoStore {
    inner: Mutex<Inner>,
}

struct Inner {
    items: ObservableVector<Todo>,
    next_id: TodoId,
}

impl Default for TodoStore {
    fn default() -> Self {
        Self::new()
    }
}

impl TodoStore {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(Inner {
                items: ObservableVector::new(),
                next_id: 1,
            }),
        }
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
        let title = title.trim();
        if title.is_empty() {
            return Err(TodoError::EmptyTitle);
        }
        if title.chars().count() > MAX_TITLE_LEN {
            return Err(TodoError::TitleTooLong { max: MAX_TITLE_LEN });
        }
        let mut inner = self.inner.lock().unwrap();
        let todo = Todo {
            id: inner.next_id,
            title: title.to_owned(),
            done: false,
            important: false,
        };
        inner.next_id += 1;
        inner.items.push_back(todo.clone());
        Ok(todo)
    }

    pub fn toggle(&self, id: TodoId) -> Result<Todo, TodoError> {
        let mut inner = self.inner.lock().unwrap();
        let index = inner.index_of(id)?;
        let mut todo = inner.items[index].clone();
        todo.done = !todo.done;
        inner.items.set(index, todo.clone());
        Ok(todo)
    }

    pub fn toggle_important(&self, id: TodoId) -> Result<Todo, TodoError> {
        let mut inner = self.inner.lock().unwrap();
        let index = inner.index_of(id)?;
        let mut todo = inner.items[index].clone();
        todo.important = !todo.important;
        inner.items.set(index, todo.clone());
        Ok(todo)
    }

    pub fn rename(&self, id: TodoId, title: &str) -> Result<Todo, TodoError> {
        let title = title.trim();
        if title.is_empty() {
            return Err(TodoError::EmptyTitle);
        }
        let mut inner = self.inner.lock().unwrap();
        let index = inner.index_of(id)?;
        let mut todo = inner.items[index].clone();
        todo.title = title.to_owned();
        inner.items.set(index, todo.clone());
        Ok(todo)
    }

    pub fn remove(&self, id: TodoId) -> Result<(), TodoError> {
        let mut inner = self.inner.lock().unwrap();
        let index = inner.index_of(id)?;
        inner.items.remove(index);
        Ok(())
    }

    /// Removes all completed items. Returns how many were removed.
    pub fn clear_completed(&self) -> usize {
        let mut inner = self.inner.lock().unwrap();
        let mut removed = 0;
        // Iterate backwards so indices stay valid.
        for index in (0..inner.items.len()).rev() {
            if inner.items[index].done {
                inner.items.remove(index);
                removed += 1;
            }
        }
        removed
    }
}

impl Inner {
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
        assert_eq!(store.clear_completed(), 2);
        assert_eq!(store.items().len(), 1);
        assert_eq!(store.remove(999), Err(TodoError::NotFound(999)));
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
        store.clear_completed();

        // Drain everything that is ready.
        while let Some(Some(batch)) = stream.next().now_or_never() {
            for diff in batch {
                diff.apply(&mut mirror);
            }
        }
        assert_eq!(mirror, store.items());
    }
}
