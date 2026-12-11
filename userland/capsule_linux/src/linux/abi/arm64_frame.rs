// NONOS Operating System (AGPL-3.0-or-later)
//! The call of an arm64 guest, put in the form the personality serves: the
//! x86_64 number of the same kernel entry point (arm64.rs), and clone
//! arguments in the order of the x86_64. the clone of arm64 takes (flags, stack,
//! parent_tid, tls, child_tid); x86_64 (flags, stack, parent_tid,
//! child_tid, tls).

use nonos_libc::{ForeignFrame, FOREIGN_NR_DIED, FOREIGN_NR_INTERRUPTED};

use super::arm64::to_x86_64;
use super::nr;

/// What to do with a frame the kernel delivered.
pub enum Canonical {
    /// Serve it; it is now in x86_64 form.
    Serve,
    /// A call with no x86_64 counterpart: answer it ENOSYS and serve nothing.
    NoSuchCall,
}

/// Rewrite `frame` in place. The notices of the kernel (a death, a tick
/// stop) carry no call and pass unchanged.
pub fn canonical(frame: &mut ForeignFrame) -> Canonical {
    if frame.nr == FOREIGN_NR_DIED || frame.nr == FOREIGN_NR_INTERRUPTED {
        return Canonical::Serve;
    }
    let Some(x86) = to_x86_64(frame.nr) else {
        return Canonical::NoSuchCall;
    };
    frame.nr = x86;
    if x86 == nr::CLONE {
        core::mem::swap(&mut frame.arg3, &mut frame.arg4);
    }
    Canonical::Serve
}
