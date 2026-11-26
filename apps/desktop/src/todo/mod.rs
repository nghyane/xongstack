//! Todo list screen (spec: spec/screens/todo-list.md).
//!
//! - `model.rs`: state + decisions, no GPUI — unit-tested.
//! - `view.rs`: store/stream/focus/timers wiring + component composition — snapshot-tested.

pub mod model;
pub mod view;

pub use model::{Filter, TodoModel};
pub use view::{InitialFocus, TodoScreen, bind_keys};
