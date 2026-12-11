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

//! IPIs and end of interrupt for `arch::interrupt_controller`: SGIs through
//! the GIC, or the IPIs of the Apple AIC when it is active, with CPUs named by
//! affinity.

use super::apple_aic;
use super::intid::intid_of;
use crate::arch::aarch64::cpu::cpu_affinity;
use crate::arch::aarch64::gic;
use crate::arch::interrupt_controller::Ipi;

/// The GIC addresses a CPU by affinity, so that is what this returns. It is
/// the same value a redistributor reports as its owner. The AIC backend
/// takes it too, and finds the CPU fast IPI target and pending word by it.
pub fn local_id() -> u32 {
    cpu_affinity()
}

/// Finish the interrupt this CPU is serving, which is the IPI whose handler
/// is calling. The GIC wants back exactly what it handed out at acknowledge
/// (on GICv2 that includes the sender), so the in-service slot is used rather
/// than `ipi`, and the EOI of the dispatcher after the handler then does nothing.
pub fn end_of_interrupt(_ipi: Ipi) {
    super::entry::complete();
}

pub fn send_ipi(target: u32, ipi: Ipi) -> Result<(), ()> {
    if apple_aic::active() {
        return apple_aic::send_ipi(target, intid_of(ipi));
    }
    gic::send_sgi(target, intid_of(ipi))
}

pub fn broadcast_ipi(ipi: Ipi) -> Result<(), ()> {
    if apple_aic::active() {
        return apple_aic::broadcast_ipi(intid_of(ipi));
    }
    gic::send_sgi_all_others(intid_of(ipi))
}
