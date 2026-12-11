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

//! Waiting for an IRQ delivery on the grants the caller owns
//! (src/syscall/microkernel/irq/wait.rs answers it).

use crate::syscall::{call_raw, N_MK_IRQ_WAIT};

/// Returned by `mk_irq_wait` when the wait slept out its whole timeout
/// and the seq never moved.
pub const MK_IRQ_WAIT_TIMED_OUT: i64 = 1;

/*
 * Blocks until any IRQ delivery moves the seq past `last_seq`, the
 * timeout lapses (0 = kernel default), or an unrelated wake lands:
 * spurious returns are expected, callers loop. `grant_id` 0 waits
 * on every grant this capsule owns; `out_seq` receives the value to
 * pass back as the next `last_seq`. Returns a negative errno on
 * failure, `MK_IRQ_WAIT_TIMED_OUT` when the full timeout lapsed with
 * the seq unmoved, and 0 for every other return (the seq moved, or an
 * early wake). Test for `< 0` to catch errors only.
 */
#[no_mangle]
pub extern "C" fn mk_irq_wait(
    grant_id: u64,
    last_seq: u64,
    timeout_ms: u64,
    out_seq: *mut u64,
) -> i64 {
    // SAFETY: the pointers are those of the caller, passed on as given; this wrapper is
    // not yet unsafe (holes.md H-57). The kernel checks each against this
    // the mappings of the process: a wrong one fails or reaches only this process.
    unsafe { call_raw(N_MK_IRQ_WAIT, [grant_id, last_seq, timeout_ms, out_seq as u64, 0, 0]) }
}
