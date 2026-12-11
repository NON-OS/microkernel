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

//! The ways a whole thread group ends at once, all through `end_group`
//! (`fault_group.rs`): on a fault, with `128 + signo`, and on an exit any
//! thread of the group asks for, with the code it gives.

use super::fault_group::end_group;

/// End the process of the calling thread on a fault, with `128 + signo`.
pub fn end_group_on_fault(signo: u8) -> ! {
    end_group_on_exception(signo, signo as i32 + 128)
}

/// The same, from an x86 exception handler: a native process ends whole
/// with `128 + signo`; a thread of a foreign guest ends alone with `guest_code`,
/// the code that handler has always given it, which its supervisor reads
/// (`signo_of` in capsule_linux).
pub fn end_group_on_exception(signo: u8, guest_code: i32) -> ! {
    end_group(signo as i32 + 128, true, guest_code)
}

/*
 * MkExitGroup: the whole process of the calling thread ends with `code`,
 * from any of its threads. MkExit ends the calling thread alone, and the group
 * ends only when its leader exits, so a thread other than the leader had no
 * way to end the process while the leader sat in a long call. Every other
 * member is torn down first with `code`, the leader among them, so the
 * MkWait of the parent reads `code`; then the caller. A thread of a foreign
 * guest ends alone, as on a fault: its supervisor owns the guest process.
 */
pub fn end_group_on_exit(code: i32) -> ! {
    end_group(code, false, code)
}
