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

//! TPIDR2_EL0, the register the AAPCS64 SME ABI keeps a task lazy ZA
//! save buffer in: EL0 reaches it once SCTLR_EL1.EnTP2 is set, which
//! `configure_sctlr` does on a core with SME while tasks are offered it.
//! Every task then has its own: kept in its FP slot at switch-out, put back
//! at switch-in, 0 for a new task and for a new program image.

use core::arch::asm;

use super::slot::FpSimdSlot;
use crate::arch::aarch64::cpu::features::{has_feature, CpuFeature};

/// Whether TPIDR2_EL0 is a task on this core: SME, offered.
pub(crate) fn in_use() -> bool {
    super::sme_switch::offered() && has_feature(CpuFeature::Sme)
}

/// At switch-out: the value of the outgoing task.
pub(super) fn keep(slot: &mut FpSimdSlot) {
    if in_use() {
        // SAFETY: the core has SME (in_use), so TPIDR2_EL0 exists; an EL1
        // read of it changes nothing.
        unsafe { asm!("mrs {}, S3_3_C13_C0_5", out(reg) slot.sme.tpidr2, options(nomem, nostack)) };
    }
}

/// At switch-in, and for a new image: the value of the task.
pub(super) fn put(slot: &FpSimdSlot) {
    if in_use() {
        // SAFETY: as in `keep`; EL0 reads only what this task wrote, or 0.
        unsafe { asm!("msr S3_3_C13_C0_5, {}", in(reg) slot.sme.tpidr2, options(nomem, nostack)) };
    }
}

/// A new program image in this task: SME closed with streaming mode and ZA
/// off, nothing saved to load back, and TPIDR2_EL0 0.
pub(super) fn fresh_image(slot: &mut FpSimdSlot) {
    discard(slot);
    slot.sme.tpidr2 = 0;
    put(slot);
}

/// SME closed with streaming mode and ZA off, and nothing saved to load
/// back: for a new image, and for the state of a redirect handler at op 2,
/// which is the handler and is dropped, not refused.
pub(super) fn discard(slot: &mut FpSimdSlot) {
    if slot.sme.open {
        // SAFETY: SME is open for this task; leaving both modes drops what
        // they held, which neither a new image nor a resumed thread may
        // see, and leaves the SVCR 0 that `close` needs.
        unsafe {
            super::sme::enter(0);
            super::sme_open::close();
        }
        slot.sme.open = false;
    }
    slot.sme.live = false;
}
