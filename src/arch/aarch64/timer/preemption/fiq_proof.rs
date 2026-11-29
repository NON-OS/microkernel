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

//! nonos-proof-timer-fiq: the tick moved to Group 0 on every CPU, so a GICv3
//! signals it as an FIQ and the FIQ vectors serve it (exceptions/handlers/
//! fiq.rs). Each CPU says when its tick moved and when it has taken a hundred
//! ticks that way.

use core::sync::atomic::{AtomicU32, Ordering};

use crate::arch::aarch64::boot::stack::MAX_CPUS;
use crate::arch::aarch64::cpu::id::cpu_id;
use crate::sys::serial::Line;

use super::state::{is_preemption_tick, phys_intid};

const REPORT_AT: u32 = 100;

static FIQ_TICKS: [AtomicU32; MAX_CPUS] = [const { AtomicU32::new(0) }; MAX_CPUS];

/// After this CPU's tick is enabled.
pub(super) fn move_tick_here() {
    let intid = phys_intid();
    let moved = crate::arch::aarch64::gic::move_to_group0_here(intid);
    Line::new().str(b"[FIQ-PROOF] cpu=").dec(cpu_id() as u64).str(b" tick intid=").dec(u64::from(intid))
        .str(if moved { b" in Group 0".as_slice() } else { b" left in Group 1".as_slice() }).end();
}

/// From the FIQ vector, for each interrupt it acknowledges.
pub fn count_fiq_tick(intid: u32) {
    let Some(count) = FIQ_TICKS.get(cpu_id()) else { return };
    if is_preemption_tick(intid) && count.fetch_add(1, Ordering::Relaxed) + 1 == REPORT_AT {
        Line::new().str(b"[FIQ-PROOF] cpu=").dec(cpu_id() as u64).str(b" took ").dec(u64::from(REPORT_AT))
            .str(b" ticks as FIQ").end();
    }
}
