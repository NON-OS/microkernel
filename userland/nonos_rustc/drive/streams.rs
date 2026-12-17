// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The standard streams of this process put on files for one call of rustc
//! in it, as a child would have them: stdin an empty file, so a probe that
//! compiles `-` reads nothing, and stdout and stderr files read back after
//! the call. One call holds them at a time: cargo runs one job (jobs 1,
//! cargo_lib.rs), each call holds a lock (cargo_rustc.rs), and the other
//! thread of cargo writes nothing while a job runs, as it draws no
//! progress without a terminal and its shell writes to a file.

use std::ffi::c_int;
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

unsafe extern "C" {
    fn dup2(old: c_int, new: c_int) -> c_int;
}

/// What a call wrote to its stdout and its stderr.
pub struct Written {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// The number of the next call, so no two calls share a directory.
static CALLS: AtomicUsize = AtomicUsize::new(0);

/// The most bytes of stdout, and of stderr, one call may write.
pub const KEPT: u64 = 16 << 20;
/// The file at `path`, refused (EFBIG) past `KEPT` bytes, read no further.
fn read_back(path: &Path) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?.take(KEPT + 1).read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).map_or(true, |n| n > KEPT) {
        let why = format!("{} is over {KEPT} bytes (EFBIG)", path.display());
        return Err(io::Error::new(io::ErrorKind::FileTooLarge, why));
    }
    Ok(bytes)
}

fn onto(from: &impl AsRawFd, fd: c_int) -> io::Result<()> {
    // SAFETY: dup2 takes two descriptor numbers and reads or writes no
    // memory of this program; `from` is open for the whole call, and `fd`
    // is 0, 1 or 2, which std reaches by number, never by a handle dup2
    // could leave dangling.
    if unsafe { dup2(from.as_raw_fd(), fd) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn flushed() -> io::Result<()> {
    io::stdout().lock().flush()?;
    io::stderr().lock().flush()
}

/// fds 0, 1 and 2 put back from `saved`; the first error, after trying all.
fn put_back(saved: &[OwnedFd; 3]) -> io::Result<()> {
    let backs: Vec<_> = saved.iter().zip([0, 1, 2]).map(|(s, fd)| onto(s, fd)).collect();
    backs.into_iter().collect()
}

/// Ok when fds 0, 1 and 2 are open, as this program must find them before
/// it opens a file: a closed one would be the fd of the next file opened,
/// and what is printed to that stream would go into the file.
///
/// # Errors
///
/// The first of them closed, EBADF.
pub fn standard_open() -> io::Result<()> {
    io::stdin().as_fd().try_clone_to_owned()?;
    io::stdout().as_fd().try_clone_to_owned()?;
    io::stderr().as_fd().try_clone_to_owned()?;
    Ok(())
}

/// `call` with fds 0, 1 and 2 on the files of a new directory under
/// `calls`, an absolute path, then put back, and what it wrote. `call`
/// must not unwind: `compile::rustc` turns a panic of the compiler into an
/// exit code.
///
/// # Errors
///
/// When the directory or a file is not made, an fd is not moved or not put
/// back, or a file is not read or is over `KEPT`; an fd not put back is an error over the
/// result of the call, as nothing this program prints after it would reach
/// its own stream.
pub fn captured<T>(calls: &Path, call: impl FnOnce() -> T) -> io::Result<(T, Written)> {
    let dir = calls.join(CALLS.fetch_add(1, Ordering::Relaxed).to_string());
    std::fs::create_dir(&dir)?;
    let new = |name: &str| File::create_new(dir.join(name));
    let files = [new("stdin")?, new("stdout")?, new("stderr")?];
    // A new file takes the lowest free fd, so one at 0, 1 or 2 means that
    // stream was closed, and moving the streams would close the file.
    if let Some(f) = files.iter().find(|f| f.as_raw_fd() <= 2) {
        let why = format!("fd {} of this process is closed (EBADF)", f.as_raw_fd());
        return Err(io::Error::new(io::ErrorKind::InvalidInput, why));
    }
    let saved = [
        io::stdin().as_fd().try_clone_to_owned()?,
        io::stdout().as_fd().try_clone_to_owned()?,
        io::stderr().as_fd().try_clone_to_owned()?,
    ];
    flushed()?;
    if let Err(e) = files.iter().zip([0, 1, 2]).try_for_each(|(f, fd)| onto(f, fd)) {
        put_back(&saved)?;
        return Err(e);
    }
    let made = call();
    let flush = flushed();
    put_back(&saved)?;
    flush?;
    let (stdout, stderr) = (read_back(&dir.join("stdout")), read_back(&dir.join("stderr")));
    std::fs::remove_dir_all(&dir)?;
    Ok((made, Written { stdout: stdout?, stderr: stderr? }))
}

#[cfg(test)]
#[path = "streams_tests.rs"]
mod tests;
