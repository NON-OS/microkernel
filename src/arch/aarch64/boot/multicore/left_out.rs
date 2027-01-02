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
use super::start_record;
use super::state::ROLL;
use crate::arch::aarch64::cpu::mpidr_affinity;
use crate::sys::serial::Line;

pub(super) fn say(index: usize, affinity: u64, reason: &[u8]) {
    let mut line = Line::new();
    line.str(b"[SMP] cpu ").dec(index as u64).str(b" (affinity ").hex(affinity);
    line.str(b") is left out: ").str(reason).end();
}

/// On the boot CPU, after `say`: how far a CPU came that said nothing itself,
/// and what stopped it, from the words it left (start_record.rs).
pub(super) fn say_last_step(index: usize) {
    let (step, fault) = start_record::last(index);
    let mut line = Line::new();
    line.str(b"[SMP] cpu ").dec(index as u64).str(b" last step: ");
    line.str(step.map_or(b"none", |step| step.text()));
    if step.is_none() && start_record::took_release(index) {
        line.str(b", but it took its release");
    }
    if let Some(fault) = fault {
        line.str(b"; exception at EL").dec(fault.level);
        line.str(b" ESR ").hex(fault.esr).str(b" ELR ").hex(fault.elr);
        line.str(b" FAR ").hex(fault.far);
    }
    line.end();
}

/// On the secondary itself, at `index`: a step of its bring-up failed. The
/// other CPUs run without it.
pub(super) fn drop_out(index: usize, reason: &str) -> ! {
    ROLL.leave_out(index);
    say(index, mpidr_affinity(), reason.as_bytes());
    park()
}
