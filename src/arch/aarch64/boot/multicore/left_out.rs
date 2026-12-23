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

//! A secondary the kernel goes on without: named on the console with the
//! reason, and parked when it is the one running.

use super::outside::park;
use super::state::ROLL;
use crate::arch::aarch64::cpu::mpidr_affinity;
use crate::sys::serial::Line;

pub(super) fn say(index: usize, affinity: u64, reason: &[u8]) {
    let mut line = Line::new();
    line.str(b"[SMP] cpu ").dec(index as u64).str(b" (affinity ").hex(affinity);
    line.str(b") is left out: ").str(reason).end();
}

/// On the secondary itself, at `index`: a step of its bring-up failed. The
/// other CPUs run without it.
pub(super) fn drop_out(index: usize, reason: &str) -> ! {
    ROLL.leave_out(index);
    say(index, mpidr_affinity(), reason.as_bytes());
    park()
}
