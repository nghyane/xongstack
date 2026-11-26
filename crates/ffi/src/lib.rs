//! `app_ffi`: uniffi bindings of `app_core` for Swift and Kotlin.
//!
//! Rules (see `AGENTS.md`):
//! - THIN wrappers only. No business logic here; add it to `app_core` and expose it.
//! - FFI types mirror core types (`TodoItem` <- `Todo`), indices are `u32`.
//! - Lists are exposed as: listener gets `Reset` with the full list first, then diffs.
//! - Every subscription returns an `Arc<TaskHandle>`; the host must keep it alive and
//!   call `cancel()` (or drop it) when the screen goes away.
//! - Async methods run on the crate's tokio runtime (`runtime::run`), so the foreign
//!   side can await them from any thread/executor.

uniffi::setup_scaffolding!();

mod runtime;
mod task_handle;
mod todo;

pub use task_handle::TaskHandle;
pub use todo::{
    TodoItem, TodoListListener, TodoListUpdate, TodoRemoval, TodoService, TodoServiceError,
};

/// Version string of the Rust core, handy for "About" screens and bug reports.
#[uniffi::export]
pub fn core_version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}
