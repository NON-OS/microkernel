// NONOS std PAL: stdout via the kernel stdout syscall, which sends the bytes
// where this process's stdout route says: its own `stdout.<pid>` inbox for
// its launcher or parent to drain, its parent's stdout, or nowhere. stderr
// via the kernel stderr syscall, by this process's stderr route: on along its
// stdout route unless its parent asked otherwise (a pipe of its own, the
// parent's stderr, or nowhere).
// Stdin reads this process's kernel stdin channel, fed by a launcher (the
// terminal). The kernel read does not block; `read` yields and asks again
// until bytes arrive.
// Each call (pal trap) takes (buf, len).

use crate::io;

const fn tag4(b: &[u8; 4]) -> i64 {
    (b[0] as i64) | ((b[1] as i64) << 8) | ((b[2] as i64) << 16) | ((b[3] as i64) << 24)
}

const N_MK_STDOUT_WRITE: i64 = tag4(b"MSOW");
const N_MK_STDERR_WRITE: i64 = tag4(b"MSEW");
const N_MK_STDIN_READ: i64 = tag4(b"MSRD");
const N_MK_YIELD: i64 = tag4(b"MYLD");
const CHUNK: usize = 240;

// Drain one chunk of this process's stdin channel. The kernel read is
// non-blocking: it returns the bytes a launcher (the terminal) has fed to
// `stdin.<pid>`, 0 when nothing is queued yet, or a negative errno.
#[inline]
unsafe fn stdin_read(ptr: *mut u8, len: usize) -> i64 {
    let ret: i64;
    unsafe {
        ret = crate::sys::pal::trap::trap(N_MK_STDIN_READ, ptr as u64, len as u64, 0, 0, 0, 0);
    }
    ret
}

#[inline]
fn raw_yield() {
    unsafe {
        crate::sys::pal::trap::trap(N_MK_YIELD, 0, 0, 0, 0, 0, 0);
    }
}

// Program stdout or stderr. Unlike the kernel debug syscall these need no
// `Capability::Debug`. The length taken, or a negative errno: EAGAIN for a
// full pipe its reader will drain, EPIPE when that reader has gone.
#[inline]
unsafe fn stream_write(call: i64, ptr: *const u8, len: usize) -> i64 {
    unsafe { crate::sys::pal::trap::trap(call, ptr as u64, len as u64, 0, 0, 0, 0) }
}

const EAGAIN: i64 = -11;
const EPIPE: i64 = -32;

pub struct Stdin;
pub struct Stdout;
pub struct Stderr;

impl Stdin {
    pub const fn new() -> Stdin {
        Stdin
    }
}

impl io::Read for Stdin {
    // Blocking read, the std contract. The kernel channel is non-blocking, so
    // spin with a yield until a launcher feeds a chunk. A negative return is
    // an unreadable channel, reported as end of input rather than an error so
    // a plain `read_to_string` terminates instead of looping.
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        loop {
            let n = unsafe { stdin_read(buf.as_mut_ptr(), buf.len()) };
            if n > 0 {
                return Ok(n as usize);
            }
            if n < 0 {
                return Ok(0);
            }
            raw_yield();
        }
    }
}

impl Stdout {
    pub const fn new() -> Stdout {
        Stdout
    }
}

impl Stderr {
    pub const fn new() -> Stderr {
        Stderr
    }
}

impl io::Write for Stdout {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        write_all_taken(N_MK_STDOUT_WRITE, buf, "MkStdoutWrite refused the write")
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl io::Write for Stderr {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        write_all_taken(N_MK_STDERR_WRITE, buf, "MkStderrWrite refused the write")
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

// Every byte the kernel took, in chunks. A full pipe is waited on, as a
// blocking write waits: its reader is alive and will drain it. The kernel's
// answer was ignored, so a full pipe lost what was written while the caller
// was told it went.
fn write_all_taken(call: i64, buf: &[u8], refused: &'static str) -> io::Result<usize> {
    let mut off = 0;
    let mut nap = 1u64;
    while off < buf.len() {
        let n = core::cmp::min(CHUNK, buf.len() - off);
        let rc = unsafe { stream_write(call, buf[off..].as_ptr(), n) };
        if rc > 0 {
            off += rc as usize;
            nap = 1;
            continue;
        }
        match rc {
            EAGAIN => {
                crate::thread::sleep(crate::time::Duration::from_millis(nap));
                nap = (nap * 2).min(10);
            }
            _ if off > 0 => return Ok(off),
            EPIPE => return Err(io::Error::from(io::ErrorKind::BrokenPipe)),
            _ => return Err(io::Error::new(io::ErrorKind::Other, refused)),
        }
    }
    Ok(buf.len())
}

pub const STDIN_BUF_SIZE: usize = 8 * 1024;

// Unix lets a write to a closed stdout descriptor (EBADF) pass as done.
// NONOS has no closed stdout: a process with no one reading already has its
// writes taken. What fails is real, a broken pipe above all, and is said.
pub fn is_ebadf(_err: &io::Error) -> bool {
    false
}

// Where a panic's message goes: stderr, by this process's stderr route,
// which is its stdout's unless its parent piped stderr apart. It returned a
// fresh Vec, so every panic message was written into a buffer and dropped,
// and a failing program, a test among them, ended with no word of why.
pub fn panic_output() -> Option<Stderr> {
    Some(Stderr::new())
}
