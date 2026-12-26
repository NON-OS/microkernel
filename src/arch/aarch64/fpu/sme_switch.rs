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

//! The SME state of a task across switches. SME is shut until the task first
//! SME instruction traps (EC 0x1D with SMTC 0); `first_use` then turns
//! FP/SIMD on for it too, since streaming moves need both, and opens SME.
//! At switch-out `out` runs before the FP/SIMD save: it stores what the
//! SVCR says is live and leaves streaming mode, so that save is legal, then
//! shuts SME. At switch-in `back_in` runs after the FP/SIMD restore, whose
//! Q registers the Z registers overlay, and loads the state back.
//!
//! Every core must grant the same vector length: the first grant is kept,
//! and a core granting another refuses SME at its trap and stops the
//! kernel at a switch-in, where the state could not be put back whole.

use core::sync::atomic::{AtomicUsize, Ordering};

use super::enable::{enable, while_open};
use super::restore::restore as fp_restore;
use super::slot::FpSimdSlot;
use super::sme::{restore, save};
use super::sme_layout::SmeLayout;
use super::sme_open::{ask, close, open, SMCR_LEN_M5};
use crate::arch::aarch64::cpu::features::{has_feature, CpuFeature};

/// Whether the SME trap of a task opens SME for it: yes. Its state is switched
/// with it and taken back when a switch picks it again; a foreign signal is
/// refused while it is live; libc handlers start with streaming mode and ZA
/// off (AAPCS64); HWCAP2 names SME at spawn; esp-capsules holds ZA, Z0 and
/// P0 across yields. A core without SME still refuses, and says why.
pub(super) const OFFERED_TO_TASKS: bool = true;

/// Whether tasks are offered SME, which their HWCAP2 then names.
pub fn offered() -> bool {
    OFFERED_TO_TASKS
}

static SVL: AtomicUsize = AtomicUsize::new(0);

/// Open SME here; the layout, if this core grants the kept vector length.
fn open_here() -> Option<SmeLayout> {
    // SAFETY: callers reach here only from a task SME trap or a switch-in
    // of a task that took that trap, so the core has SME; EL2 leaves it
    // untrapped (asm/el2.h).
    let svl = unsafe { open(SMCR_LEN_M5) };
    let kept = match SVL.compare_exchange(0, svl, Ordering::Relaxed, Ordering::Relaxed) {
        Ok(_) => svl,
        Err(kept) => kept,
    };
    let layout = SmeLayout::new(svl, has_feature(CpuFeature::Sme2))
        .filter(|l| svl == kept && l.size() <= super::sme_slot::AREA);
    if layout.is_none() {
        // SAFETY: nothing has entered streaming mode or ZA since `open`.
        unsafe { close() };
    }
    layout
}

/// The vector length this CPU grants tasks, 0 without SME. Asked while no task
/// has SME open here. RDSVL traps while FP is shut, so FP is open for the
/// asking and left as it was.
pub(crate) fn length_here() -> u64 {
    if !has_feature(CpuFeature::Sme) {
        return 0;
    }
    // SAFETY: the core has SME, which EL2 leaves untrapped (asm/el2.h), and no
    // task has it open here, so the SVCR is 0 across both.
    while_open(|| unsafe {
        let svl = ask(SMCR_LEN_M5);
        close();
        svl as u64
    })
}

/// The first SME use of the task. False refuses it: no SME, or a vector
/// length other than the kept one.
pub(super) fn first_use(slot: &mut FpSimdSlot) -> bool {
    if !has_feature(CpuFeature::Sme) {
        return false;
    }
    if !slot.enabled {
        enable();
        // SAFETY: the unit is on; `slot.ctx` is the saved state of this task.
        unsafe { fp_restore(&slot.ctx) };
        slot.enabled = true;
        slot.dirty = true;
    }
    let Some(layout) = open_here() else { return false };
    slot.sme.area();
    slot.sme.layout = Some(layout);
    slot.sme.open = true;
    true
}

/// Whether the task is in streaming mode or has ZA on now, which a kernel
/// FP/SIMD move may not run under.
pub(super) fn live(slot: &FpSimdSlot) -> bool {
    // SAFETY: `open` says SME is open on this CPU for this task, so reading
    // SVCR does not trap; it changes nothing.
    slot.sme.open && unsafe { super::sme::svcr() } & 0b11 != 0
}

/// At switch-out, before the FP/SIMD save.
pub(super) fn out(slot: &mut FpSimdSlot) {
    let (true, Some(layout)) = (slot.sme.open, slot.sme.layout) else { return };
    let area = slot.sme.area();
    // SAFETY: SME is open for this task and FP/SIMD with it (`first_use`);
    // the area is AREA bytes, 16-aligned, and holds `layout`.
    slot.sme.saved = unsafe { save(area, &layout) };
    slot.sme.live = slot.sme.saved.svcr != 0;
    // SAFETY: `save` left the SVCR 0.
    unsafe { close() };
    slot.sme.open = false;
}

/// At switch-in, after the FP/SIMD restore.
pub(super) fn back_in(slot: &mut FpSimdSlot) {
    let (true, Some(layout)) = (slot.sme.live, slot.sme.layout) else { return };
    if open_here() != Some(layout) {
        panic!("SME: this core grants another streaming vector length than the task's state");
    }
    let area = slot.sme.area();
    // SAFETY: SME is open and FP/SIMD is on (the FP/SIMD restore ran); the
    // area holds what `out` stored with `layout` and `saved`.
    unsafe { restore(area, &layout, slot.sme.saved) };
    slot.sme.open = true;
    slot.sme.live = false;
}
