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

//! Boot proof (nonos-proof-sme), after the round trips: two slots stand
//! for two tasks and go through the halves of the switch. Task A opens SME
//! by `first_use`, fills Z, P and ZA with one pattern in streaming mode
//! with ZA on, and is switched out; task B does the same with another
//! pattern in streaming mode alone, each with its own TPIDR2_EL0. Switched
//! back in, each must find its own state, SVCR and TPIDR2_EL0, and B no ZA.
//! SME and FP/SIMD are shut at the end.

use super::slot::FpSimdSlot;
use super::sme::{restore, save, Saved};
use super::sme_layout::{SmeLayout, SVCR_SM, SVCR_ZA};
use super::sme_proof::{ok, AREAS};
use super::sme_switch::first_use;
use super::switch::{in_slot, out_slot};
use crate::sys::serial::Line;

const FPSR: u64 = 0x1f;

pub(super) fn run(layout: &SmeLayout) {
    let (mut a, mut b) = (FpSimdSlot::zeroed(), FpSimdSlot::zeroed());
    // SAFETY: the boot CPU alone runs the proof, once, after the round
    // trips are done with the areas; each is AREA bytes, 16-aligned.
    let (got_a, got_b) = unsafe { two_tasks(layout, &mut a, &mut b) };
    super::disable();
    Line::new().str(b"[SME-PROOF] switch: a=").str(ok(got_a)).str(b" b=").str(ok(got_b)).end();
}

/// # Safety
/// As `run` says of the areas.
unsafe fn two_tasks(l: &SmeLayout, a: &mut FpSimdSlot, b: &mut FpSimdSlot) -> (bool, bool) {
    let n = l.size();
    let (a_was, b_was) = (
        Saved { svcr: SVCR_SM | SVCR_ZA, fpsr: FPSR, fpcr: 0 },
        Saved { svcr: SVCR_SM, fpsr: 0, fpcr: 0 },
    );
    // SAFETY: the areas are statics only the proof touches (this fn
    // contract); `first_use` opened SME and FP/SIMD before each load, and
    // each move covers `l`, which fits an area.
    unsafe {
        let [pa, pb, check] = &mut *core::ptr::addr_of_mut!(AREAS);
        for i in 0..n {
            pa.0[i] = (i % 241) as u8 + 3;
            pb.0[i] = (i % 233) as u8 + 7;
        }
        if !first_use(a) {
            return (false, false);
        }
        restore(pa.0.as_ptr(), l, a_was);
        tpidr2(Some(TP_A));
        out_slot(a);
        if !first_use(b) {
            return (false, false);
        }
        restore(pb.0.as_ptr(), l, b_was);
        tpidr2(Some(TP_B));
        out_slot(b);

        in_slot(a);
        let got_a = save(check.0.as_mut_ptr(), l) == a_was
            && check.0[..n] == pa.0[..n]
            && tpidr2(None) == TP_A;
        out_slot(a);
        in_slot(b);
        let got_b = save(check.0.as_mut_ptr(), l) == b_was
            && check.0[..l.za()] == pb.0[..l.za()]
            && tpidr2(None) == TP_B;
        out_slot(b);
        (got_a, got_b)
    }
}

const TP_A: u64 = 0x7a7a_0001;
const TP_B: u64 = 0x7b7b_0002;

/// Write TPIDR2_EL0 (Some), or read it (None); 0 where it is not in use.
pub(super) fn tpidr2(v: Option<u64>) -> u64 {
    if !super::sme_tpidr2::in_use() {
        return 0;
    }
    let mut out = 0;
    // SAFETY: the core has SME (in_use), so TPIDR2_EL0 exists; EL1 moves
    // it, and no task runs on this CPU during the proof.
    unsafe {
        match v {
            Some(w) => {
                core::arch::asm!("msr S3_3_C13_C0_5, {}", in(reg) w, options(nomem, nostack))
            }
            None => {
                core::arch::asm!("mrs {}, S3_3_C13_C0_5", out(reg) out, options(nomem, nostack))
            }
        }
    }
    out
}
