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
    sync::Mutex,
};

use eyeball_im::Vector;
use serde::{Deserialize, Serialize};

use crate::{Todo, TodoId};

/// Version written into every file. Loading any other version is an error, never a wipe.
pub const FORMAT_VERSION: u32 = 1;

/// A storage failure, as a message for logs and the UI. Kept as text so
/// [`TodoError`](crate::TodoError) stays `Clone + Eq` and crosses the FFI easily.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct StorageError(pub String);

/// What a storage hands back when the store opens.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Saved {
    pub todos: Vec<Todo>,
    /// The next id to hand out. Kept with the list so ids never repeat, even after the
    /// newest item was deleted.
    pub next_id: TodoId,
}

/// Loads and saves the whole list. Called with the store's lock held, after every change.
pub trait TodoStorage: Send + Sync {
    /// The saved list (an empty one if nothing was saved yet).
    fn load(&self) -> Result<Saved, StorageError>;
    /// Replaces what is saved. Must be atomic: after a failure the previous content is
    /// still readable.
    fn save(&self, todos: &Vector<Todo>, next_id: TodoId) -> Result<(), StorageError>;
}

/// One JSON file, written atomically (temp file, fsync, rename, fsync of the folder).
///
/// Loading takes an exclusive lock on `<file>.lock`, held as long as this value lives: a
/// second app instance gets an error instead of silently overwriting the first one's work.
#[derive(Debug)]
pub struct JsonFile {
    path: PathBuf,
    lock: Mutex<Option<fs::File>>,
}

impl JsonFile {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            lock: Mutex::new(None),
        }
    }

    fn sibling(&self, suffix: &str) -> PathBuf {
        let mut name = self.path.file_name().unwrap_or_default().to_os_string();
        name.push(suffix);
        self.path.with_file_name(name)
    }

    fn dir(&self) -> Option<&Path> {
        self.path.parent().filter(|d| !d.as_os_str().is_empty())
    }

    fn take_lock(&self) -> Result<(), StorageError> {
        let mut held = self.lock.lock().unwrap();
        if held.is_some() {
            return Ok(());
        }
        if let Some(dir) = self.dir() {
            fs::create_dir_all(dir).map_err(|e| fail("cannot create", dir, e))?;
        }
        let path = self.sibling(".lock");
        let file = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .map_err(|e| fail("cannot open", &path, e))?;
        match file.try_lock() {
            Ok(()) => {
                *held = Some(file);
                Ok(())
            }
            Err(fs::TryLockError::WouldBlock) => Err(StorageError(format!(
                "{} is open in another window",
                self.path.display()
            ))),
            Err(fs::TryLockError::Error(e)) => Err(fail("cannot lock", &path, e)),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct File {
    version: u32,
    /// Absent in files written before it existed: then max id + 1.
    #[serde(default)]
    next_id: Option<TodoId>,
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
    fn load(&self) -> Result<Saved, StorageError> {
        self.take_lock()?;
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Saved {
                    todos: Vec::new(),
                    next_id: 1,
                });
            }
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
        let todos: Vec<Todo> = file.todos.into_iter().map(Todo::from).collect();
        let after_max = todos.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        Ok(Saved {
            next_id: file.next_id.unwrap_or(0).max(after_max),
            todos,
        })
    }

    fn save(&self, todos: &Vector<Todo>, next_id: TodoId) -> Result<(), StorageError> {
        self.take_lock()?;
        let file = File {
            version: FORMAT_VERSION,
            next_id: Some(next_id),
            todos: todos.iter().map(Record::from).collect(),
        };
        let json =
            serde_json::to_vec_pretty(&file).map_err(|e| fail("cannot encode", &self.path, e))?;
        let tmp = self.sibling(".tmp");
        let write = || -> std::io::Result<()> {
            let mut f = fs::File::create(&tmp)?;
            f.write_all(&json)?;
            f.sync_all()?;
            fs::rename(&tmp, &self.path)?;
            // Make the rename itself durable (Unix; Windows cannot open a folder).
            #[cfg(unix)]
            if let Some(dir) = self.dir() {
                fs::File::open(dir)?.sync_all()?;
            }
            Ok(())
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

    /// A fresh path under the system temp dir; the directory is created on first use.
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
        pub saved: Arc<Mutex<Saved>>,
        pub fail: Arc<Mutex<bool>>,
    }

    impl TodoStorage for Shared {
        fn load(&self) -> Result<Saved, StorageError> {
            let mut saved = self.saved.lock().unwrap().clone();
            saved.next_id = saved.next_id.max(1);
            Ok(saved)
        }
        fn save(&self, todos: &Vector<Todo>, next_id: TodoId) -> Result<(), StorageError> {
            if *self.fail.lock().unwrap() {
                return Err(StorageError("disk full".into()));
            }
            *self.saved.lock().unwrap() = Saved {
                todos: todos.iter().cloned().collect(),
                next_id,
            };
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
            Saved {
                todos: Vec::new(),
                next_id: 1
            },
            "missing file = empty list"
        );

        let todos: Vector<Todo> = (1..=3).map(|i| todo(i, "Mua sữa · đồ ăn")).collect();
        file.save(&todos, 9).unwrap();
        let saved = file.load().unwrap();
        assert_eq!(saved.todos, todos.iter().cloned().collect::<Vec<_>>());
        assert_eq!(saved.next_id, 9);
        assert!(!file.sibling(".tmp").exists(), "temp file is renamed away");
    }

    #[test]
    fn files_without_next_id_still_load() {
        let path = temp_file("todos.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            r#"{"version": 1, "todos": [{"id": 4, "title": "a", "done": false}]}"#,
        )
        .unwrap();
        assert_eq!(JsonFile::new(&path).load().unwrap().next_id, 5);
    }

    #[test]
    fn corrupt_or_newer_files_are_errors_not_wipes() {
        let path = temp_file("todos.json");
        let file = JsonFile::new(&path);
        file.save(&Vector::new(), 1).unwrap();

        fs::write(&path, "{ not json").unwrap();
        assert!(file.load().unwrap_err().0.contains("cannot parse"));

        fs::write(&path, r#"{"version": 99, "todos": []}"#).unwrap();
        assert!(file.load().unwrap_err().0.contains("version 99"));
        // The file is left as it was for the user (or a migration) to deal with.
        assert!(fs::read_to_string(&path).unwrap().contains("99"));
    }

    #[test]
    fn a_second_instance_cannot_open_the_same_file() {
        let path = temp_file("todos.json");
        let first = JsonFile::new(&path);
        first.load().unwrap();
        let second = JsonFile::new(&path);
        assert!(second.load().unwrap_err().0.contains("another window"));
        drop(first);
        assert!(
            second.load().is_ok(),
            "the lock goes with the first instance"
        );
    }
}
