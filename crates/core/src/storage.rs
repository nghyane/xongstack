//! Where the todo list lives between launches.
//!
//! [`TodoStore`](crate::TodoStore) talks to a [`TodoStorage`]; the default is [`JsonFile`].
//! Swap in another implementation (SQLite, a sync service) without touching the store's
//! callers: they keep calling the same methods and subscribing to the same diffs.
//!
//! The file format is private to this module (`Record`), so the domain type [`Todo`]
//! can change without breaking files on disk; bump [`FORMAT_VERSION`] and migrate here.

use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use eyeball_im::Vector;
use serde::{Deserialize, Serialize};

use crate::Todo;

/// Version written into every file. Loading any other version is an error, never a wipe.
pub const FORMAT_VERSION: u32 = 1;

/// A storage failure, as a message for logs and the UI. Kept as text so
/// [`TodoError`](crate::TodoError) stays `Clone + Eq` and crosses the FFI easily.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct StorageError(pub String);

/// Loads and saves the whole list. Called with the store's lock held, after every change.
pub trait TodoStorage: Send + Sync {
    /// The saved list, or an empty list if nothing was saved yet.
    fn load(&self) -> Result<Vec<Todo>, StorageError>;
    /// Replaces what is saved with `todos`. Must be atomic: after a failure the
    /// previous content is still readable.
    fn save(&self, todos: &Vector<Todo>) -> Result<(), StorageError>;
}

/// One JSON file, written atomically (temp file, fsync, rename).
#[derive(Clone, Debug)]
pub struct JsonFile {
    path: PathBuf,
}

impl JsonFile {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn temp_path(&self) -> PathBuf {
        let mut name = self.path.file_name().unwrap_or_default().to_os_string();
        name.push(".tmp");
        self.path.with_file_name(name)
    }
}

#[derive(Serialize, Deserialize)]
struct File {
    version: u32,
    todos: Vec<Record>,
}

#[derive(Serialize, Deserialize)]
struct Record {
    id: u64,
    title: String,
    done: bool,
    #[serde(default)]
    important: bool,
}

impl From<&Todo> for Record {
    fn from(t: &Todo) -> Self {
        Self {
            id: t.id,
            title: t.title.clone(),
            done: t.done,
            important: t.important,
        }
    }
}

impl From<Record> for Todo {
    fn from(r: Record) -> Self {
        Self {
            id: r.id,
            title: r.title,
            done: r.done,
            important: r.important,
        }
    }
}

fn fail(what: &str, path: &Path, e: impl std::fmt::Display) -> StorageError {
    StorageError(format!("{what} {}: {e}", path.display()))
}

impl TodoStorage for JsonFile {
    fn load(&self) -> Result<Vec<Todo>, StorageError> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(fail("cannot read", &self.path, e)),
        };
        let file: File =
            serde_json::from_str(&text).map_err(|e| fail("cannot parse", &self.path, e))?;
        if file.version != FORMAT_VERSION {
            return Err(fail(
                "unsupported format in",
                &self.path,
                format!("version {} (expected {FORMAT_VERSION})", file.version),
            ));
        }
        Ok(file.todos.into_iter().map(Todo::from).collect())
    }

    fn save(&self, todos: &Vector<Todo>) -> Result<(), StorageError> {
        if let Some(dir) = self.path.parent().filter(|d| !d.as_os_str().is_empty()) {
            fs::create_dir_all(dir).map_err(|e| fail("cannot create", dir, e))?;
        }
        let file = File {
            version: FORMAT_VERSION,
            todos: todos.iter().map(Record::from).collect(),
        };
        let json =
            serde_json::to_vec_pretty(&file).map_err(|e| fail("cannot encode", &self.path, e))?;
        let tmp = self.temp_path();
        let write = || -> std::io::Result<()> {
            let mut f = fs::File::create(&tmp)?;
            f.write_all(&json)?;
            f.sync_all()?;
            fs::rename(&tmp, &self.path)
        };
        write().map_err(|e| {
            let _ = fs::remove_file(&tmp);
            fail("cannot write", &self.path, e)
        })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;

    /// A fresh path under the system temp dir; the directory is created by `save`.
    pub(crate) fn temp_file(name: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir()
            .join(format!("app-core-test-{}-{nanos}", std::process::id()))
            .join(name)
    }

    /// In-memory storage shared between "launches"; can be told to fail.
    #[derive(Clone, Default)]
    pub(crate) struct Shared {
        pub saved: Arc<Mutex<Vec<Todo>>>,
        pub fail: Arc<Mutex<bool>>,
    }

    impl TodoStorage for Shared {
        fn load(&self) -> Result<Vec<Todo>, StorageError> {
            Ok(self.saved.lock().unwrap().clone())
        }
        fn save(&self, todos: &Vector<Todo>) -> Result<(), StorageError> {
            if *self.fail.lock().unwrap() {
                return Err(StorageError("disk full".into()));
            }
            *self.saved.lock().unwrap() = todos.iter().cloned().collect();
            Ok(())
        }
    }

    fn todo(id: u64, title: &str) -> Todo {
        Todo {
            id,
            title: title.into(),
            done: id.is_multiple_of(2),
            important: id == 3,
        }
    }

    #[test]
    fn json_round_trip_and_missing_file() {
        let file = JsonFile::new(temp_file("todos.json"));
        assert_eq!(
            file.load().unwrap(),
            Vec::new(),
            "missing file = empty list"
        );

        let todos: Vector<Todo> = (1..=3).map(|i| todo(i, "Mua sữa · đồ ăn")).collect();
        file.save(&todos).unwrap();
        assert_eq!(
            file.load().unwrap(),
            todos.iter().cloned().collect::<Vec<_>>()
        );
        assert!(!file.temp_path().exists(), "temp file is renamed away");
    }

    #[test]
    fn corrupt_or_newer_files_are_errors_not_wipes() {
        let path = temp_file("todos.json");
        let file = JsonFile::new(&path);
        file.save(&Vector::new()).unwrap();

        fs::write(&path, "{ not json").unwrap();
        assert!(file.load().unwrap_err().0.contains("cannot parse"));

        fs::write(&path, r#"{"version": 99, "todos": []}"#).unwrap();
        assert!(file.load().unwrap_err().0.contains("version 99"));
        // The file is left as it was for the user (or a migration) to deal with.
        assert!(fs::read_to_string(&path).unwrap().contains("99"));
    }
}
