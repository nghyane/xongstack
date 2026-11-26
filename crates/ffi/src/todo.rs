use std::{sync::Arc, time::Duration};

use app_core::{Todo, TodoError, TodoStore, VectorDiff};
use futures_util::StreamExt;

use crate::{runtime, task_handle::TaskHandle};

// ---------------------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TodoItem {
    pub id: u64,
    pub title: String,
    pub done: bool,
    pub important: bool,
}

impl From<Todo> for TodoItem {
    fn from(t: Todo) -> Self {
        Self {
            id: t.id,
            title: t.title,
            done: t.done,
            important: t.important,
        }
    }
}

/// Mirror of `eyeball_im::VectorDiff` for the foreign side.
/// Apply updates in order; `Reset` replaces the whole list.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum TodoListUpdate {
    Append { values: Vec<TodoItem> },
    Clear,
    PushFront { value: TodoItem },
    PushBack { value: TodoItem },
    PopFront,
    PopBack,
    Insert { index: u32, value: TodoItem },
    Set { index: u32, value: TodoItem },
    Remove { index: u32 },
    Truncate { length: u32 },
    Reset { values: Vec<TodoItem> },
}

impl From<VectorDiff<Todo>> for TodoListUpdate {
    fn from(diff: VectorDiff<Todo>) -> Self {
        let items = |v: app_core::Vector<Todo>| v.into_iter().map(TodoItem::from).collect();
        let idx = |i: usize| u32::try_from(i).expect("list index exceeds u32");
        match diff {
            VectorDiff::Append { values } => Self::Append {
                values: items(values),
            },
            VectorDiff::Clear => Self::Clear,
            VectorDiff::PushFront { value } => Self::PushFront {
                value: value.into(),
            },
            VectorDiff::PushBack { value } => Self::PushBack {
                value: value.into(),
            },
            VectorDiff::PopFront => Self::PopFront,
            VectorDiff::PopBack => Self::PopBack,
            VectorDiff::Insert { index, value } => Self::Insert {
                index: idx(index),
                value: value.into(),
            },
            VectorDiff::Set { index, value } => Self::Set {
                index: idx(index),
                value: value.into(),
            },
            VectorDiff::Remove { index } => Self::Remove { index: idx(index) },
            VectorDiff::Truncate { length } => Self::Truncate {
                length: idx(length),
            },
            VectorDiff::Reset { values } => Self::Reset {
                values: items(values),
            },
        }
    }
}

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum TodoServiceError {
    #[error("title must not be empty")]
    EmptyTitle,
    #[error("title is too long (max {max} characters)")]
    TitleTooLong { max: u32 },
    #[error("todo {id} not found")]
    NotFound { id: u64 },
}

impl From<TodoError> for TodoServiceError {
    fn from(e: TodoError) -> Self {
        match e {
            TodoError::EmptyTitle => Self::EmptyTitle,
            TodoError::TitleTooLong { max } => Self::TitleTooLong { max: max as u32 },
            TodoError::NotFound(id) => Self::NotFound { id },
        }
    }
}

/// Implemented by Swift/Kotlin. Called from a background thread: hop to the main
/// thread/actor yourself before touching UI state.
#[uniffi::export(callback_interface)]
pub trait TodoListListener: Send + Sync {
    fn on_update(&self, updates: Vec<TodoListUpdate>);
}

/// Opaque undo token returned by `remove` / `clear_completed`.
#[derive(uniffi::Object)]
pub struct TodoRemoval {
    inner: std::sync::Mutex<Option<app_core::Removal>>,
    count: u32,
}

impl TodoRemoval {
    fn new(removal: app_core::Removal) -> Arc<Self> {
        let count = removal.len() as u32;
        Arc::new(Self {
            inner: std::sync::Mutex::new(Some(removal)),
            count,
        })
    }
}

#[uniffi::export]
impl TodoRemoval {
    /// How many items were removed.
    pub fn count(&self) -> u32 {
        self.count
    }
}

// ---------------------------------------------------------------------------------------
// Service
// ---------------------------------------------------------------------------------------

#[derive(uniffi::Object)]
pub struct TodoService {
    store: Arc<TodoStore>,
}

#[uniffi::export]
impl TodoService {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            store: Arc::new(TodoStore::new()),
        })
    }

    /// Sends `Reset` with the current list synchronously, then streams diffs.
    /// Keep the returned handle alive for as long as you want updates.
    pub fn subscribe(&self, listener: Box<dyn TodoListListener>) -> Arc<TaskHandle> {
        let (initial, mut stream) = self.store.subscribe();
        listener.on_update(vec![VectorDiff::Reset { values: initial }.into()]);
        let task = runtime::handle().spawn(async move {
            while let Some(batch) = stream.next().await {
                listener.on_update(batch.into_iter().map(Into::into).collect());
            }
        });
        Arc::new(TaskHandle::new(task))
    }

    pub fn items(&self) -> Vec<TodoItem> {
        self.store.items().into_iter().map(Into::into).collect()
    }

    pub fn remaining_count(&self) -> u32 {
        self.store.remaining_count() as u32
    }

    pub fn add(&self, title: String) -> Result<TodoItem, TodoServiceError> {
        Ok(self.store.add(&title)?.into())
    }

    pub fn toggle(&self, id: u64) -> Result<TodoItem, TodoServiceError> {
        Ok(self.store.toggle(id)?.into())
    }

    pub fn toggle_important(&self, id: u64) -> Result<TodoItem, TodoServiceError> {
        Ok(self.store.toggle_important(id)?.into())
    }

    pub fn rename(&self, id: u64, title: String) -> Result<TodoItem, TodoServiceError> {
        Ok(self.store.rename(id, &title)?.into())
    }

    /// Removes an item. Keep the returned object to offer "Undo" (`restore`).
    pub fn remove(&self, id: u64) -> Result<Arc<TodoRemoval>, TodoServiceError> {
        Ok(TodoRemoval::new(self.store.remove(id)?))
    }

    /// Removes all completed items. `count()` on the result is how many were removed.
    pub fn clear_completed(&self) -> Arc<TodoRemoval> {
        TodoRemoval::new(self.store.clear_completed())
    }

    /// Undoes a removal. Calling it twice (or after the items came back) is a no-op.
    pub fn restore(&self, removal: Arc<TodoRemoval>) {
        if let Some(r) = removal.inner.lock().unwrap().take() {
            self.store.restore(r);
        }
    }

    /// Example of an async API: pretends to fetch items from the network.
    /// Becomes `async throws` in Swift and `suspend` in Kotlin.
    pub async fn import_samples(&self, count: u32) -> Result<u32, TodoServiceError> {
        let store = self.store.clone();
        runtime::run(async move {
            tokio::time::sleep(Duration::from_millis(300)).await;
            for i in 1..=count {
                store.add(&format!("Sample task {i}"))?;
            }
            Ok(count)
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    #[derive(Default)]
    struct Recorder(Mutex<Vec<TodoListUpdate>>);
    impl TodoListListener for Arc<Recorder> {
        fn on_update(&self, updates: Vec<TodoListUpdate>) {
            self.0.lock().unwrap().extend(updates);
        }
    }

    #[test]
    fn subscribe_sends_reset_first_then_diffs() {
        let service = TodoService::new();
        service.add("existing".into()).unwrap();
        let rec = Arc::new(Recorder::default());
        let handle = service.subscribe(Box::new(rec.clone()));

        let added = service.add("new".into()).unwrap();
        runtime::handle().block_on(async { tokio::time::sleep(Duration::from_millis(50)).await });

        let got = rec.0.lock().unwrap().clone();
        assert!(matches!(&got[0], TodoListUpdate::Reset { values } if values.len() == 1));
        assert_eq!(got[1], TodoListUpdate::PushBack { value: added });
        handle.cancel();
    }

    #[test]
    fn errors_are_mapped() {
        let service = TodoService::new();
        assert!(matches!(
            service.add(" ".into()),
            Err(TodoServiceError::EmptyTitle)
        ));
        let removal = service
            .add("x".into())
            .and_then(|t| service.remove(t.id))
            .unwrap();
        assert_eq!(removal.count(), 1);
        service.restore(removal.clone());
        service.restore(removal);
        assert_eq!(service.items().len(), 1);
        assert!(matches!(
            service.toggle(42),
            Err(TodoServiceError::NotFound { id: 42 })
        ));
    }

    #[test]
    fn async_import() {
        let service = TodoService::new();
        let n = runtime::handle()
            .block_on(service.import_samples(3))
            .unwrap();
        assert_eq!(n, 3);
        assert_eq!(service.items().len(), 3);
    }
}
