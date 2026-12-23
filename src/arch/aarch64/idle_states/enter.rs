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

//! Waiting for an interrupt in the deepest state that is safe to enter.

use core::arch::asm;
use core::sync::atomic::Ordering;

use super::allow::allow;
use super::budget::budget_us;
use super::call::{enter_state, Chosen};
use super::format::is_standby;
use super::select::pick;
use super::table::{EXTENDED, REFUSED, TREE};
use crate::arch::aarch64::boot::multicore::roster;
use crate::arch::aarch64::cpu::mpidr_affinity;

/// Wait for an interrupt and take it. Called and returns with IRQs masked.
pub fn wait() {
    if !chosen().is_some_and(|state| enter(&state)) {
        // Masked: WFI ends for an interrupt that is pending though masked
        // (DDI 0487, Wait for Interrupt). Opened before it instead, the wake
        // could be taken between the two and the WFI then wait for the next.
        // SAFETY: WFI only waits. No `nomem`: what the caller published
        // before the wait must not move past it.
        unsafe { asm!("wfi", options(nostack)) };
    }
    // The ISB is a context synchronization event, at which a pending,
    // now unmasked interrupt is taken before the mask goes back.
    // SAFETY: IRQ and FIQ open only for the ISB, where a pending interrupt
    // is taken by its installed handler, and are masked again after.
    unsafe { asm!("msr daifclr, #3", "isb", "msr daifset, #3", options(nostack)) };
}

/// Whether the firmware took this CPU into `chosen` and it came back. A state
/// refused is not asked for again.
fn enter(chosen: &Chosen) -> bool {
    if enter_state(chosen).is_ok() {
        return true;
    }
    if let Some(refused) = REFUSED.get(chosen.cpu) {
        let bit = 1u8.checked_shl(chosen.index.into()).unwrap_or(0);
        refused.fetch_or(bit, Ordering::Relaxed);
    }
    false
}

/// The state this CPU may enter now, if any beats a plain WFI.
fn chosen() -> Option<Chosen> {
    let extended = *EXTENDED.get()?;
    let tree = TREE.get()?;
    let cpu = roster::index_of(mpidr_affinity())?;
    // The idle lists are in the order of the tree, the index those of the roster.
    let list = tree.cpus.get(roster::tree_index(cpu)?)?.indices();
    let refused = REFUSED.get(cpu)?.load(Ordering::Relaxed);
    let index = pick(tree.states(), list, extended, refused, budget_us(), allow(cpu))?;
    let state = *tree.states().get(usize::from(index))?;
    Some(Chosen { cpu, index, state, standby: is_standby(state.param, extended) })
}
