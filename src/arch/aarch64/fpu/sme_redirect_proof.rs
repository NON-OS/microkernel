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

//! Boot proof (nonos-proof-sme), after the switch proof: a redirect
//! (adr/0002-thread-redirect.md) through the delivery and op 2 halves a
//! thread go through. A slot in streaming mode with ZA on, Z, P and ZA
//! patterned, TPIDR2_EL0, FPSR and FPCR set, is delivered: it must be left
//! with SME shut and TPIDR2_EL0 0. A handler then opens SME on the same
//! slot and loads its own pattern, TPIDR2_EL0 and FPCR. Op 2 must discard
//! all of the handler and give back every byte the slot held.

use super::held::{blank, give_back_slot, keep_slot};
use super::slot::FpSimdSlot;
use super::sme::{restore, save, Saved};
use super::sme_layout::{SmeLayout, SVCR_SM, SVCR_ZA};
use super::sme_proof::{ok, AREAS};
use super::sme_switch::first_use;
use super::sme_switch_proof::tpidr2;
use crate::sys::serial::Line;

const TP_THREAD: u64 = 0x7c7c_0003;
const TP_HANDLER: u64 = 0x7d7d_0004;
/// RMode round towards minus infinity: a value FPCR does not hold at reset.
const FPCR_THREAD: u64 = 0x0080_0000;

pub(super) fn run(layout: &SmeLayout) {
    let mut t = FpSimdSlot::zeroed();
    // SAFETY: the boot CPU alone runs the proof, once, after the switch
    // proof is done with the areas; each is AREA bytes, 16-aligned.
    let (delivered, restored) = unsafe { redirect(layout, &mut t) };
    tpidr2(Some(0));
    super::disable();
    Line::new()
        .str(b"[SME-REDIRECT] delivered=")
        .str(ok(delivered))
        .str(b" restored=")
        .str(ok(restored))
        .str(b" handler-sme=")
        .str(if restored { b"discarded".as_slice() } else { b"kept".as_slice() })
        .end();
}

/// # Safety
/// As `run` says of the areas.
unsafe fn redirect(l: &SmeLayout, t: &mut FpSimdSlot) -> (bool, bool) {
    let n = l.size();
    let thread = Saved { svcr: SVCR_SM | SVCR_ZA, fpsr: 0x1f, fpcr: FPCR_THREAD };
    let Some(mut held) = blank() else { return (false, false) };
    // SAFETY: the areas are statics only the proof touches (this fn
    // contract); `first_use` opened SME and FP/SIMD before each load, and
    // each move covers `l`, which fits an area.
    unsafe {
        let [pt, ph, check] = &mut *core::ptr::addr_of_mut!(AREAS);
        for i in 0..n {
            pt.0[i] = (i % 239) as u8 + 5;
            ph.0[i] = (i % 229) as u8 + 9;
        }
        if !first_use(t) {
            return (false, false);
        }
        restore(pt.0.as_ptr(), l, thread);
        tpidr2(Some(TP_THREAD));

        keep_slot(t, &mut held);
        let delivered = !t.sme.open && tpidr2(None) == 0;

        if !first_use(t) {
            return (delivered, false);
        }
        restore(ph.0.as_ptr(), l, Saved { svcr: SVCR_SM | SVCR_ZA, fpsr: 0, fpcr: 0 });
        tpidr2(Some(TP_HANDLER));

        give_back_slot(t, &mut held);
        let restored = save(check.0.as_mut_ptr(), l) == thread
            && check.0[..n] == pt.0[..n]
            && tpidr2(None) == TP_THREAD;
        fpcr_zero();
        (delivered, restored)
    }
}

/// FPCR back to its reset value, by its encoding: the kernel is built
/// without the FP feature, whose register names the assembler wants.
fn fpcr_zero() {
    // SAFETY: FP/SIMD is open (`first_use`), so FPCR does not trap; only
    // the floating-point state depends of the proof on it.
    unsafe { core::arch::asm!("msr S3_3_C4_C4_0, xzr", options(nomem, nostack)) };
}
