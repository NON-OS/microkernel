//! A child on NONOS, over `std::process` of the NONOS standard library.
//! NONOS gives a process no signal for the end of its child, so the end is
//! awaited by a thread that asks for it every `REAP_SLICE`.

use super::stdio::stdio;
use crate::process::kill::Kill;
use crate::process::SpawnedChild;
use crate::sync::oneshot;

use std::future::Future;
use std::io;
use std::pin::Pin;
use std::process::{Child as StdChild, ExitStatus};
use std::sync::{Arc, Mutex, MutexGuard};
use std::task::{Context, Poll};
use std::time::Duration;

/// How late the end of a child may be seen.
const REAP_SLICE: Duration = Duration::from_millis(10);

#[must_use = "futures do nothing unless polled"]
#[derive(Debug)]
pub(crate) struct Child {
    id: u32,
    child: Arc<Mutex<StdChild>>,
    ended: Option<oneshot::Receiver<()>>,
}

pub(crate) fn build_child(mut child: StdChild) -> io::Result<SpawnedChild> {
    let stdin = child.stdin.take().map(stdio).transpose()?;
    let stdout = child.stdout.take().map(stdio).transpose()?;
    let stderr = child.stderr.take().map(stdio).transpose()?;
    let id = child.id();
    Ok(SpawnedChild {
        child: Child { id, child: Arc::new(Mutex::new(child)), ended: None },
        stdin,
        stdout,
        stderr,
    })
}

fn locked(child: &Mutex<StdChild>) -> io::Result<MutexGuard<'_, StdChild>> {
    child.lock().map_err(|_| io::Error::other("child process lock poisoned"))
}

impl Child {
    pub(crate) fn id(&self) -> u32 {
        self.id
    }

    pub(crate) fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        locked(&self.child)?.try_wait()
    }
}

impl Kill for Child {
    fn kill(&mut self) -> io::Result<()> {
        locked(&self.child)?.kill()
    }
}

/// Tells `ended` once the child has ended, or stops when nobody waits.
fn reap(child: Arc<Mutex<StdChild>>, ended: oneshot::Sender<()>) {
    while !ended.is_closed() {
        match locked(&child).and_then(|mut c| c.try_wait()) {
            Ok(None) => std::thread::sleep(REAP_SLICE),
            Ok(Some(_)) | Err(_) => {
                let _ = ended.send(());
                return;
            }
        }
    }
}

impl Future for Child {
    type Output = io::Result<ExitStatus>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let inner = Pin::get_mut(self);
        if let Some(status) = inner.try_wait()? {
            return Poll::Ready(Ok(status));
        }
        let ended = match inner.ended.take() {
            Some(rx) => rx,
            None => {
                let (tx, rx) = oneshot::channel();
                let child = Arc::clone(&inner.child);
                std::thread::Builder::new()
                    .name("tokio-child-reap".into())
                    .spawn(move || reap(child, tx))?;
                rx
            }
        };
        if Pin::new(inner.ended.insert(ended)).poll(cx).is_pending() {
            return Poll::Pending;
        }
        inner.ended = None;
        match inner.try_wait()? {
            Some(status) => Poll::Ready(Ok(status)),
            None => Poll::Ready(Err(io::Error::other("child process end not seen"))),
        }
    }
}
