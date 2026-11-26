//! One tokio runtime for the whole FFI layer.
//!
//! We do not rely on uniffi's `async_runtime = "tokio"`: instead each exported async fn
//! spawns its work here and awaits the `JoinHandle`, which any executor can poll
//! (Swift's cooperative pool, Kotlin coroutines). Listener tasks are spawned here too.

use std::{future::Future, sync::OnceLock};

use tokio::runtime::{Builder, Handle, Runtime};

static RUNTIME: OnceLock<Runtime> = OnceLock::new();

pub(crate) fn handle() -> &'static Handle {
    RUNTIME
        .get_or_init(|| {
            Builder::new_multi_thread()
                // Mobile apps (and iOS extensions in particular) are memory constrained.
                .worker_threads(std::thread::available_parallelism().map_or(2, |n| n.get().min(4)))
                .max_blocking_threads(2)
                .thread_name("app-core")
                .enable_all()
                .build()
                .expect("failed to build tokio runtime")
        })
        .handle()
}

/// Runs `fut` on the FFI runtime and waits for its result.
pub(crate) async fn run<F>(fut: F) -> F::Output
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    match handle().spawn(fut).await {
        Ok(output) => output,
        Err(err) if err.is_panic() => std::panic::resume_unwind(err.into_panic()),
        Err(err) => panic!("FFI task was cancelled: {err}"),
    }
}
