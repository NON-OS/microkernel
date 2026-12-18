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

//! The way back to user from a shim.

use x86_64::structures::idt::InterruptStackFrame;

/// Parks a flagged thread once its trap from user is served: it returns to
/// no user instruction (`process/exit/park.rs`). Only the shims of a gate on
/// the stack of the thread call it: on an IST stack a parked CPU would
/// stand where the next trap of that vector writes, so a thread there is
/// parked by the tick.
pub(super) fn leave(f: *const InterruptStackFrame) {
    if super::frame(f).code_segment & 3 == 3 {
        crate::process::exit::park_if_ending();
    }
}
