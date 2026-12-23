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

//! The bytes the calls that copy capsule artifacts hold together. A call
//! reserves what it will copy before it copies anything and gives it back
//! when it returns, whether it spawned, verified or failed, or at the
//! teardown of its thread when that thread is killed while a copy yields
//! (held_bytes.rs). One that would pass IN_FLIGHT_MAX beside the others,
//! take its process past OWN_MAX, leave the heap under its floor, or find
//! every record held, is refused ENOMEM and copies nothing.
//!
//! Lock order: `LEDGER`, then the read lock of the process table, then the
//! state of a process (`alive`). `give_back` takes `LEDGER` alone, from a
//! teardown that holds none of them.

use spin::Mutex;

use super::bounds::{call_bytes, hold_admitted, own_admitted, Artifact};
use super::held_bytes::{reserve, Held, Ledger};
use crate::memory::heap::constants::USER_MAP_FLOOR;
use crate::syscall::microkernel::errnos::ERRNO_NOMEM;

static LEDGER: Mutex<Ledger> = Mutex::new(Ledger::new());

/// Reserve the bytes `blobs` will take, or ENOMEM.
pub(crate) fn hold(blobs: &[(Artifact, u32)]) -> Result<Held<'static>, i64> {
    let total = call_bytes(blobs);
    let free = crate::memory::heap::get_allocator().free_bytes();
    // The thread whose teardown gives the bytes back; 0 for the kernel.
    let thread = crate::process::current_pid().unwrap_or(0);
    // Its process, whichever of its threads asks; the kernel is its own.
    let group = crate::services::registry::caller_group().unwrap_or(thread);
    let alive = || thread == 0 || crate::process::exit::alive(thread);
    let admitted =
        |now, own| hold_admitted(now, total, free, USER_MAP_FLOOR) && own_admitted(own, total);
    reserve(&LEDGER, thread, group, alive, total, admitted).ok_or(ERRNO_NOMEM)
}

/// Give back every reservation the thread `pid` holds: its teardown, once
/// it is a zombie (process/exit/forget.rs). The teardown may run with
/// interrupts masked (the fault path of a group), so the wait answers TLB
/// shootdowns.
pub(crate) fn give_back(pid: u32) {
    crate::smp::lock_responsive(&LEDGER).forget(pid);
}
