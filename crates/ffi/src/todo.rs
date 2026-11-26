use std::{sync::Arc, time::Duration};

use app_core::{JsonFile, Todo, TodoError, TodoStore, VectorDiff};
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
    /// Saving or loading failed (disk full, unreadable file…). Nothing was changed.
    /// (Not `message`: that name clashes with `Throwable.message` in Kotlin.)
    #[error("storage: {reason}")]
    Storage { reason: String },
}

impl From<TodoError> for TodoServiceError {
    fn from(e: TodoError) -> Self {
        match e {
            TodoError::EmptyTitle => Self::EmptyTitle,
            TodoError::TitleTooLong { max } => Self::TitleTooLong { max: max as u32 },
            TodoError::NotFound(id) => Self::NotFound { id },
            TodoError::Storage(reason) => Self::Storage { reason },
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
    /// In-memory service: nothing is saved. For tests and previews.
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            store: Arc::new(TodoStore::new()),
        })
    }

    /// Opens (or creates) the list saved at `path`, a JSON file in the app's data
    /// directory. Every change is saved before it is shown. An unreadable file is an
    /// error, not a wipe: show it, or fall back to `new()` for this launch.
    #[uniffi::constructor]
    pub fn open(path: String) -> Result<Arc<Self>, TodoServiceError> {
        Ok(Arc::new(Self {
            store: Arc::new(TodoStore::open(JsonFile::new(path))?),
        }))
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
    pub fn clear_completed(&self) -> Result<Arc<TodoRemoval>, TodoServiceError> {
        Ok(TodoRemoval::new(self.store.clear_completed()?))
    }

    /// Undoes a removal. Calling it twice (or after the items came back) is a no-op.
    /// If saving fails the token is kept, so Undo can be tried again.
    pub fn restore(&self, removal: Arc<TodoRemoval>) -> Result<(), TodoServiceError> {
        let mut slot = removal.inner.lock().unwrap();
        if let Some(r) = slot.as_ref() {
            self.store.restore(r)?;
            *slot = None;
        }
        Ok(())
    }

    /// Example of an async API: pretends to fetch items from the network.
    /// Becomes `async throws` in Swift and `suspend` in Kotlin.
    /// All or nothing (one change, one save). The store saves to disk, so the work runs on
    /// a blocking thread, not on a runtime worker.
    pub async fn import_samples(&self, count: u32) -> Result<u32, TodoServiceError> {
        let store = self.store.clone();
        runtime::run(async move {
            tokio::time::sleep(Duration::from_millis(300)).await;
            let titles: Vec<String> = (1..=count).map(|i| format!("Sample task {i}")).collect();
            tokio::task::spawn_blocking(move || {
                let titles: Vec<&str> = titles.iter().map(String::as_str).collect();
                store.add_many(&titles)
            })
            .await
            .expect("import task panicked")?;
            Ok(count)
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;

    /// Forwards every batch to a channel, so tests wait for updates instead of sleeping.
    struct Recorder(mpsc::Sender<Vec<TodoListUpdate>>);
    impl TodoListListener for Recorder {
        fn on_update(&self, updates: Vec<TodoListUpdate>) {
            let _ = self.0.send(updates);
        }
    }

    #[test]
    fn subscribe_sends_reset_first_then_diffs() {
        let service = TodoService::new();
        service.add("existing".into()).unwrap();
        let (tx, rx) = mpsc::channel();
        let handle = service.subscribe(Box::new(Recorder(tx)));
        let wait = || rx.recv_timeout(Duration::from_secs(5)).expect("an update");

        let first = wait();
        assert!(matches!(&first[..], [TodoListUpdate::Reset { values }] if values.len() == 1));
        let added = service.add("new".into()).unwrap();
        assert_eq!(wait(), vec![TodoListUpdate::PushBack { value: added }]);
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
        service.restore(removal.clone()).unwrap();
        service.restore(removal).unwrap();
        assert_eq!(service.items().len(), 1);
        assert!(matches!(
            service.toggle(42),
            Err(TodoServiceError::NotFound { id: 42 })
        ));
    }

    #[test]
    fn open_saves_and_reloads() {
        let dir = std::env::temp_dir().join(format!("app-ffi-test-{}", std::process::id()));
        let path = dir.join("todos.json").to_string_lossy().into_owned();
        let _ = std::fs::remove_dir_all(&dir);

        let service = TodoService::open(path.clone()).unwrap();
        service.add("Mua sữa".into()).unwrap();
        drop(service);
        let service = TodoService::open(path.clone()).unwrap();
        assert_eq!(service.items()[0].title, "Mua sữa");

        std::fs::write(&path, "garbage").unwrap();
        assert!(matches!(
            TodoService::open(path),
            Err(TodoServiceError::Storage { .. })
        ));
        let _ = std::fs::remove_dir_all(&dir);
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
