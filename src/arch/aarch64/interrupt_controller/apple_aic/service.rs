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

//! The line of each CPU in service, so a shared line is unmasked exactly once at
//! its end of interrupt, and nested service puts the outer line back.

use core::sync::atomic::{AtomicU32, Ordering};

use super::setup::AIC;
use crate::arch::aarch64::boot::stack::MAX_CPUS;
use crate::arch::aarch64::cpu::cpu_id;

const IDLE: u32 = u32::MAX;

// The line of each CPU in service, so a shared line is unmasked exactly once.
// Only the owning CPU touches its slot, with interrupts masked.
static IN_SERVICE: [AtomicU32; MAX_CPUS] = [const { AtomicU32::new(IDLE) }; MAX_CPUS];

pub(in super::super) fn enter(line: u32) -> u32 {
    IN_SERVICE[cpu_id()].swap(line, Ordering::Relaxed)
}

/// End of interrupt for the line in service: a shared line is unmasked; an
/// IPI or the tick has nothing to end.
pub(in super::super) fn complete() {
    let line = IN_SERVICE[cpu_id()].swap(IDLE, Ordering::Relaxed);
    if line != IDLE {
        if let Some(aic) = AIC.get() {
            aic.finish(line);
        }
    }
}

pub(in super::super) fn leave(outer: u32) {
    IN_SERVICE[cpu_id()].store(outer, Ordering::Relaxed);
}
