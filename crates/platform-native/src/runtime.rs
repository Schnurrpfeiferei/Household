use std::io;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use platform::{BoxFuture, Clock, Spawner};
use tokio::runtime::{Builder, Handle, Runtime};

/// A tokio runtime owned by a native shell. Dropping it stops every task.
pub struct NativeRuntime {
    runtime: Option<Runtime>,
}

impl NativeRuntime {
    pub fn new() -> io::Result<Self> {
        let runtime = Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("app-core")
            .enable_all()
            .build()?;
        Ok(Self {
            runtime: Some(runtime),
        })
    }

    pub fn spawner(&self) -> TokioSpawner {
        // `runtime` is only taken in `drop`.
        let runtime = self.runtime.as_ref().expect("runtime is running");
        TokioSpawner(runtime.handle().clone())
    }
}

impl Drop for NativeRuntime {
    fn drop(&mut self) {
        // Never block the dropping thread: it may be a UI thread, or itself a
        // thread of another runtime, where a blocking drop panics.
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}

/// Spawns core tasks onto a tokio runtime.
#[derive(Clone)]
pub struct TokioSpawner(pub Handle);

impl Spawner for TokioSpawner {
    fn spawn(&self, task: BoxFuture<'static, ()>) {
        self.0.spawn(task);
    }
}

/// Wall clock and tokio timers. Sleeps must be polled on a tokio runtime.
#[derive(Clone, Copy, Default)]
pub struct NativeClock;

impl Clock for NativeClock {
    fn now_ms(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or_default()
    }

    fn sleep(&self, duration: Duration) -> BoxFuture<'static, ()> {
        Box::pin(async move { tokio::time::sleep(duration).await })
    }
}
