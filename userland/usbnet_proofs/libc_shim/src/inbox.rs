// NONOS Operating System (AGPL-3.0-or-later)
//! The own inbox of the core, where the requests of net.core arrive. Most proofs
//! call its answer directly, so nothing arrives here and replies go
//! nowhere; one that runs the whole service loop plays the callers.

use std::cell::RefCell;

/// The callers of the service, played by a proof.
pub trait Callers {
    /// The next request as (sender, bytes), or `None` when none came in time.
    fn next(&mut self, wait_ms: u64) -> Option<(u32, Vec<u8>)>;
    fn replied(&mut self, to: u32, reply: &[u8]);
}

thread_local! {
    static CALLERS: RefCell<Option<Box<dyn Callers>>> = const { RefCell::new(None) };
}

/// Play the callers on this thread with `c`.
pub fn play_callers(c: impl Callers + 'static) {
    CALLERS.with(|s| *s.borrow_mut() = Some(Box::new(c)));
}

pub fn mk_ipc_recv_from(_ep: u64, buf: *mut u8, len: usize, ms: u64, from: *mut u32) -> i64 {
    let next = CALLERS.with(|s| s.borrow_mut().as_mut().and_then(|c| c.next(ms)));
    let Some((sender, bytes)) = next else { return 0 };
    let n = bytes.len().min(len);
    // SAFETY: the core passes its own buffer of `len` bytes, `n <= len`, and
    // a pointer to its own u32.
    unsafe {
        core::ptr::copy_nonoverlapping(bytes.as_ptr(), buf, n);
        *from = sender;
    }
    n as i64
}

pub fn mk_ipc_reply(pid: u32, buf: *const u8, len: usize) -> i64 {
    CALLERS.with(|s| {
        if let Some(c) = s.borrow_mut().as_mut() {
            // SAFETY: the core passes its own buffer with its length.
            c.replied(pid, unsafe { core::slice::from_raw_parts(buf, len) });
        }
    });
    len as i64
}
