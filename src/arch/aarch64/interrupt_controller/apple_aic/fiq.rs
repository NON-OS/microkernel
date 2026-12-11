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

use super::ipi::take_ipi;
use crate::arch::aarch64::apple::{fiq_sources, sysregs};
use crate::arch::aarch64::timer::tick_line;

/// What a FIQ came to on an Apple core.
pub(in super::super) enum Fiq {
    Line(u32),
    /// A source was raising it and has been dealt with, or withdrew.
    Withdrawn,
    /// No source this kernel knows of was raising it.
    Unexplained,
}

/// One source per FIQ: an IPI first, then the tick. A source still raising
/// raises the FIQ again once this one returns, so nothing is dropped by not
/// serving it now. A source the kernel does not use is quieted, or it would
/// raise the FIQ for ever.
pub(in super::super) fn take_fiq() -> Fiq {
    let raised = fiq_sources::raised(&sysregs::snapshot());
    if raised.fast_ipi {
        sysregs::clear_fast_ipi();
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
