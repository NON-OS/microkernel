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

//! The FIQ a core raises for itself: the fast IPI, the EL1 timers and the
//! performance counters, with no register that names the source, so each is
//! read from the registers of the core and served or quieted in turn.

use core::sync::atomic::{AtomicU32, Ordering};

use super::ipi::take_ipi;
use crate::arch::aarch64::apple::{fiq_lost, fiq_sources, sysregs};
use crate::arch::aarch64::boot::stack::MAX_CPUS;
use crate::arch::aarch64::cpu::cpu_id;
use crate::arch::aarch64::timer::tick_line;

/// What a FIQ came to on an Apple core.
pub(in super::super) enum Fiq {
    Line(u32),
    /// A source was raising it and has been dealt with, or withdrew.
    Withdrawn,
    /// No source this kernel knows of raises it, and it keeps coming.
    Unexplained,
}

// The unexplained FIQs of each CPU in a row. Only the CPU itself touches its
// slot, with FIQs masked.
static LOST: [AtomicU32; MAX_CPUS] = [const { AtomicU32::new(0) }; MAX_CPUS];

/// What the FIQ this CPU took came to. One with no source left raising it
/// is let go, unless they keep coming (`fiq_lost`).
pub(in super::super) fn take_fiq() -> Fiq {
    let taken = one_source();
    let slot = &LOST[cpu_id()];
    let explained = !matches!(taken, Fiq::Unexplained);
    let (run, stuck) = fiq_lost::after(slot.load(Ordering::Relaxed), explained);
    slot.store(run, Ordering::Relaxed);
    if explained || stuck {
        taken
    } else {
        Fiq::Withdrawn
    }
}

/// One source per FIQ: an IPI first, then the tick. A source still raising
/// raises the FIQ again once this one returns, so nothing is dropped by not
/// serving it now. A source the kernel does not use is quieted, or it would
/// raise the FIQ for ever.
fn one_source() -> Fiq {
    let raised = fiq_sources::raised(&sysregs::snapshot());
    if raised.fast_ipi {
        sysregs::clear_fast_ipi();
        super::reached::note();
    }
    if let Some(line) = take_ipi() {
        return Fiq::Line(line);
    }
    if raised.phys_timer {
        match tick_line() {
            Some(line) => return Fiq::Line(line),
            // Firing before the tick has a line: nothing can serve it yet,
            // and the tick unmasks it when it arms.
            None => sysregs::mask_phys_timer(),
        }
    }
    if raised.virt_timer {
        sysregs::mask_virt_timer();
    }
    if raised.core_pmc || raised.uncore_pmc {
        sysregs::quiet_counters();
    }
    if raised.any() {
        Fiq::Withdrawn
    } else {
        Fiq::Unexplained
    }
}
