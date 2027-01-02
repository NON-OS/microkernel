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

//! How many accesses each CPU ran again, for the log: nothing else shows that
//! a CPU meets such a fault at all.

use core::sync::atomic::{AtomicU64, Ordering::Relaxed};

use crate::smp::MAX_CPUS;
use crate::sys::serial::Line;

/// Written by the CPU it is of alone, so a load and a store are enough.
static RUN_AGAIN: [AtomicU64; MAX_CPUS] = [const { AtomicU64::new(0) }; MAX_CPUS];
/// The sum last said. The boot CPU alone says it.
static SAID: AtomicU64 = AtomicU64::new(0);

pub(super) fn note(cpu: usize) {
    if let Some(count) = RUN_AGAIN.get(cpu) {
        count.store(count.load(Relaxed) + 1, Relaxed);
    }
}

/// One line with the sum and each CPU that has any, `grown` only when there
/// are more than were said last. For the tick of the boot CPU.
pub(crate) fn say_run_again(grown: bool) {
    let sum = RUN_AGAIN.iter().map(|count| count.load(Relaxed)).sum();
    if grown && sum == SAID.load(Relaxed) {
        return;
    }
    SAID.store(sum, Relaxed);
    let mut line = Line::new();
    line.str(b"[MMU] accesses run again after an early fault: ").dec(sum);
    for (cpu, count) in RUN_AGAIN.iter().enumerate() {
        match count.load(Relaxed) {
            0 => {}
            count => _ = line.str(b" cpu").dec(cpu as u64).str(b"=").dec(count),
        }
    }
    line.end();
}
