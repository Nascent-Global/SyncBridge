//! A thread for the network, so that an interface never has to wait for it.

use std::io;
use std::sync::{Arc, mpsc};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use tokio::sync::oneshot;

use super::{Error, Node, Result};

/// Long enough to tell the other side, short enough not to notice.
const GOODBYE: Duration = Duration::from_millis(500);

/// Work on a node that goes on until it's done or dropped, and reports events of type `E`.
pub(super) struct Background<E> {
    events: mpsc::Receiver<E>,
    /// Dropping this tells the thread to stop.
    stop: Option<oneshot::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl<E: Send + 'static> Background<E> {
    /// `failed` turns what stopped the work into the last event.
    pub fn start(
        name: &str,
        failed: impl FnOnce(Error) -> E + Send + 'static,
        open: impl AsyncFnOnce() -> Result<Node> + Send + 'static,
        work: impl AsyncFnOnce(Arc<Node>, mpsc::Sender<E>) -> Result<()> + Send + 'static,
    ) -> io::Result<Self> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        let (sender, events) = mpsc::channel();
        let (stop, mut stopped) = oneshot::channel::<()>();

        let run = move || {
            let result = runtime.block_on(async {
                let node = tokio::select! {
                    node = open() => Arc::new(node?),
                    _ = &mut stopped => return Ok(()),
                };
                let result = tokio::select! {
                    result = work(node.clone(), sender.clone()) => result,
                    _ = stopped => Ok(()),
                };
                // Say goodbye, so the other side doesn't have to notice the silence.
                let _ = tokio::time::timeout(GOODBYE, node.close()).await;
                result
            });
            if let Err(error) = result {
                let _ = sender.send(failed(error));
            }
        };
        Ok(Self {
            events,
            stop: Some(stop),
            thread: Some(thread::Builder::new().name(name.into()).spawn(run)?),
        })
    }

    /// Everything that has happened since last time.
    pub fn events(&self) -> impl Iterator<Item = E> + '_ {
        self.events.try_iter()
    }
}

impl<E> Drop for Background<E> {
    fn drop(&mut self) {
        self.stop.take();
        // Quick, and it makes sure that half-finished files are gone.
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
