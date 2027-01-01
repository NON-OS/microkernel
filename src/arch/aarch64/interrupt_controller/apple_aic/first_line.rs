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

//! Which cores take shared lines. The AIC picks the core for each, and no
//! register says which, so a core is named at the first one it takes.

use core::sync::atomic::{AtomicBool, Ordering};

use crate::arch::aarch64::boot::stack::MAX_CPUS;
use crate::arch::aarch64::cpu::cpu_id;

// Only the CPU itself touches its slot, with interrupts masked.
static TAKEN: [AtomicBool; MAX_CPUS] = [const { AtomicBool::new(false) }; MAX_CPUS];

pub(super) fn say_first(line: u32) {
    let cpu = cpu_id();
    if TAKEN[cpu].load(Ordering::Relaxed) {
        return;
    }
    TAKEN[cpu].store(true, Ordering::Relaxed);
    let mut said = crate::sys::serial::Line::new();
    said.str(b"[AIC] cpu ").dec(cpu as u64).str(b" takes shared lines, first ");
    said.dec(u64::from(line)).end();
}
