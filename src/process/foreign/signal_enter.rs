// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! A parked guest leaving into a signal handler, or back out of one, with
//! its FPU state kept by `signal_fpu`.

use crate::arch::context::SavedUser;
use crate::arch::guest::resume;

use super::signal_fpu::{enter_fpu, leave_fpu};

/// `ctx` came through `from_words`; the guest is the running thread.
pub(super) fn deliver(pid: u32, ctx: SavedUser) -> ! {
    enter_fpu(pid);
    // SAFETY: `from_words` checked `ctx`, and the running thread
    // address space is installed.
    unsafe { resume(ctx, tls_of(pid)) }
}

/// As `deliver`, leaving the handler.
pub(super) fn sigreturn(pid: u32, ctx: SavedUser) -> ! {
    leave_fpu(pid);
    // SAFETY: the same reasons as in `deliver`.
    unsafe { resume(ctx, tls_of(pid)) }
}

/// The thread pointer `pid` control block holds, which `from_words` also
/// put in the context.
fn tls_of(pid: u32) -> u64 {
    crate::process::with_process(pid, |pcb| pcb.get_tls_base()).unwrap_or(0)
}
