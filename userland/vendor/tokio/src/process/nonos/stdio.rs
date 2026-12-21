//! The pipes of a child as tokio reads and writes them: on the blocking
//! pool, as on Windows (`pipe.rs` says why).

use super::pipe::{Pipe, SharedPipe};
use crate::io::{blocking::Blocking, AsyncRead, AsyncWrite, ReadBuf};

use std::io;
use std::pin::Pin;
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};

#[derive(Debug)]
pub(crate) struct ChildStdio {
    raw: Arc<Mutex<Pipe>>,
    io: Blocking<SharedPipe>,
}

pub(crate) fn stdio<T: Into<Pipe>>(end: T) -> io::Result<ChildStdio> {
    let raw = Arc::new(Mutex::new(end.into()));
    // SAFETY: the Read of SharedPipe reads only into the buffer it is handed
    // and reports the length the pipe of the standard library read.
    let io = unsafe { Blocking::new(SharedPipe(Arc::clone(&raw))) };
    Ok(ChildStdio { raw, io })
}

/// The pipe back as a `Stdio`, refused while a read or write on the
/// blocking pool still holds it.
pub(crate) fn convert_to_stdio(child_stdio: ChildStdio) -> io::Result<Stdio> {
    let ChildStdio { raw, io } = child_stdio;
    drop(io);
    let busy = || io::Error::new(io::ErrorKind::ResourceBusy, "child pipe in use by the runtime");
    let pipe = Arc::try_unwrap(raw).map_err(|_| busy())?.into_inner().map_err(|_| busy())?;
    Ok(match pipe {
        Pipe::In(end) => Stdio::from(end),
        Pipe::Out(end) => Stdio::from(end),
        Pipe::Err(end) => Stdio::from(end),
    })
}

impl AsyncRead for ChildStdio {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut self.io).poll_read(cx, buf)
    }
}

impl AsyncWrite for ChildStdio {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.io).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.io).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.io).poll_shutdown(cx)
    }
}
