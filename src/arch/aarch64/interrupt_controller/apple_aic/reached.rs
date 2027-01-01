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

//! Whether the fast IPI reaches each core, asked once when they are all up. A
//! core it never reaches still finds what was sent at its next tick, so
//! nothing but slow wakes would show it.

use core::sync::atomic::{AtomicBool, Ordering};

use super::ipi::raise;
use crate::arch::aarch64::boot::multicore::checkin_wait::CheckinWait;
use crate::arch::aarch64::boot::multicore::{is_left_out, roster};
use crate::arch::aarch64::boot::stack::MAX_CPUS;
use crate::arch::aarch64::cpu::cpu_id;
use crate::arch::aarch64::timer::current_time_ns;
use crate::sys::serial::Line;

static REACHED: [AtomicBool; MAX_CPUS] = [const { AtomicBool::new(false) }; MAX_CPUS];

/// This CPU found a fast IPI pending in its own register.
pub(super) fn note() {
    REACHED[cpu_id()].store(true, Ordering::Relaxed);
}

/// Send `line`, which must ask nothing of a core at rest, to every other core
/// and say how many took it within the time of a check-in, all together.
pub(in super::super) fn say_reached(line: u32) {
    // The boot CPU runs this, at index 0.
    let others = || (1..roster::len()).filter(|&index| !is_left_out(index));
    let reached = |index: usize| REACHED[index].load(Ordering::Relaxed);
    for index in others() {
        REACHED[index].store(false, Ordering::Relaxed);
        raise(index, line);
    }
    let mut wait = CheckinWait::new(current_time_ns());
    let (mut asked, mut took) = (0, 0);
    for index in others() {
        asked += 1;
        while !reached(index) && !wait.is_over(current_time_ns()) {
            core::hint::spin_loop();
        }
        if reached(index) {
            took += 1;
        } else {
            Line::new().str(b"[AIC] cpu ").dec(index as u64).str(b" takes no fast IPI").end();
        }
    }
    let mut said = Line::new();
    said.str(b"[AIC] ")
        .dec(took)
        .str(b" of ")
        .dec(asked)
        .str(b" other cores take a fast IPI")
        .end();
}
