//! `app_core`: the single source of truth for business logic and UI-ready state.
//!
//! Rules (see `AGENTS.md`):
//! - No UI framework, no FFI, no async runtime in this crate. It must stay usable from
//!   GPUI (desktop, direct Rust dependency) and from `app_ffi` (mobile, via uniffi).
//! - State that a screen renders lives here. Lists are exposed as an initial snapshot
//!   plus a stream of [`VectorDiff`] batches (the same pattern as `matrix-sdk-ui`).
//! - Every mutation goes through a method on a store; UIs never mutate state directly.
//! - Persistence sits behind [`TodoStorage`] (default [`JsonFile`]); a change is saved
//!   before it becomes visible.

mod storage;
mod todo;

pub use eyeball_im::{Vector, VectorDiff};
pub use storage::{FORMAT_VERSION, JsonFile, StorageError, TodoStorage};
pub use todo::{Removal, Todo, TodoError, TodoId, TodoStore, TodoStream};
