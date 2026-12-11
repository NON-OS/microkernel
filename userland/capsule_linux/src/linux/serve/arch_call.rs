// NONOS Operating System (AGPL-3.0-or-later)
//! A delivered call in the form the personality serves. x86_64 guests'
//! calls already are; an arm64 guest are translated (abi/arm64_frame.rs),
//! and one with no counterpart is answered ENOSYS here.

use nonos_libc::ForeignFrame;

/// True when `frame` is to be served.
#[cfg(target_arch = "aarch64")]
pub(super) fn served(frame: &mut ForeignFrame) -> bool {
    use crate::linux::abi::arm64_frame::{canonical, Canonical};
    use crate::linux::abi::errno;
    match canonical(frame) {
        Canonical::Serve => true,
        Canonical::NoSuchCall => {
            let _ = nonos_libc::mk_foreign_reply(frame.pid, errno::fail(errno::ENOSYS));
            false
        }
    }
}

/// True when `frame` is to be served: always, as delivered.
#[cfg(not(target_arch = "aarch64"))]
pub(super) fn served(_frame: &mut ForeignFrame) -> bool {
    true
}
