//! The pipes of a child on NONOS. The NONOS standard library reads and
//! writes them by blocking calls and gives them no readiness the I/O driver
//! could wait on, so `stdio.rs` runs these calls on the blocking pool.

use std::io::{self, Read, Write};
use std::process::{ChildStderr, ChildStdin, ChildStdout};
use std::sync::{Arc, Mutex};

/// One end of a pipe to the child: written for stdin, read for the others.
#[derive(Debug)]
pub(crate) enum Pipe {
    In(ChildStdin),
    Out(ChildStdout),
    Err(ChildStderr),
}

impl From<ChildStdin> for Pipe {
    fn from(end: ChildStdin) -> Pipe {
        Pipe::In(end)
    }
}

impl From<ChildStdout> for Pipe {
    fn from(end: ChildStdout) -> Pipe {
        Pipe::Out(end)
    }
}

impl From<ChildStderr> for Pipe {
    fn from(end: ChildStderr) -> Pipe {
        Pipe::Err(end)
    }
}

/// A read of stdin or a write of stdout or stderr, which Linux answers EBADF.
fn wrong_way(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, format!("{what} on the wrong end of a child pipe"))
}

/// The pipe shared with the blocking pool, so `convert_to_stdio` can take it
/// back once no call on it is under way.
#[derive(Debug)]
pub(super) struct SharedPipe(pub(super) Arc<Mutex<Pipe>>);

impl SharedPipe {
    fn with<R>(&self, f: impl FnOnce(&mut Pipe) -> io::Result<R>) -> io::Result<R> {
        let mut pipe = self.0.lock().map_err(|_| io::Error::other("child pipe lock poisoned"))?;
        f(&mut pipe)
    }
}

impl Read for SharedPipe {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.with(|pipe| match pipe {
            Pipe::Out(end) => end.read(buf),
            Pipe::Err(end) => end.read(buf),
            Pipe::In(_) => Err(wrong_way("read")),
        })
    }
}

impl Write for SharedPipe {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.with(|pipe| match pipe {
            Pipe::In(end) => end.write(buf),
            Pipe::Out(_) | Pipe::Err(_) => Err(wrong_way("write")),
        })
    }

    fn flush(&mut self) -> io::Result<()> {
        self.with(|pipe| match pipe {
            Pipe::In(end) => end.flush(),
            Pipe::Out(_) | Pipe::Err(_) => Ok(()),
        })
    }
}
