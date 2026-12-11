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

//! Boot proof (nonos-proof-sme), on the boot CPU once: load a pattern into
//! Z, P, ZA and ZT0 with the restore path, save it with the save path, and
//! hold the saved bytes and FPSR to the pattern. Then enter streaming mode
//! and ZA afresh, which zeroes them, and save again: the zeros show the
//! first comparison could fail. Last, restore the first save and compare
//! once more. SME is shut again when it ends.

use super::sme::{restore, save, Saved};
use super::sme_layout::{SmeLayout, SVCR_SM, SVCR_ZA};
use super::sme_open::{close, open, SMCR_LEN_M5};
use super::sme_slot::AREA;
use crate::arch::aarch64::cpu::features::{has_feature, CpuFeature};
use crate::sys::serial::Line;

const FPSR: u64 = 0x1f;

#[repr(C, align(16))]
pub(super) struct Area(pub(super) [u8; AREA]);

pub(super) static mut AREAS: [Area; 3] = [const { Area([0; AREA]) }; 3];

pub fn run() {
    if !has_feature(CpuFeature::Sme) {
        Line::new().str(b"[SME-PROOF] no SME on this core").end();
        return;
    }
    super::enable();
    // SAFETY: the core has SME (checked above), and EL2 leaves it untrapped
    // (asm/el2.h sets CPTR_EL2.SMEN).
    let svl = unsafe { open(SMCR_LEN_M5) };
    let Some(layout) =
        SmeLayout::new(svl, has_feature(CpuFeature::Sme2)).filter(|l| l.size() <= AREA)
    else {
        Line::new().str(b"[SME-PROOF] refused: svl=").dec(svl as u64).end();
        return;
    };
    // SAFETY: the boot CPU alone runs this, once, so the areas have no
    // other user; each is AREA bytes, 16-aligned, and `layout` fits in it.
    let (held, zeroed, back) = unsafe { round_trips(&layout) };
    // SAFETY: `round_trips` left the SVCR 0.
    unsafe { close() };
    super::disable();
    Line::new()
        .str(b"[SME-PROOF] svl=")
        .dec(svl as u64)
        .str(b" sme2=")
        .dec(layout.sme2.into())
        .str(b" saved=")
        .str(ok(held))
        .str(b" entering-zeroed=")
        .str(ok(zeroed))
        .str(b" restored=")
        .str(ok(back))
        .end();
    super::sme_switch_proof::run(&layout);
    super::sme_redirect_proof::run(&layout);
    super::sme_redirect_thread_proof::run(&layout);
}

pub(super) fn ok(b: bool) -> &'static [u8] {
    if b {
        b"yes"
    } else {
        b"no"
    }
}

/// # Safety
/// As `run` says of the areas; SME and FP/SIMD are open at EL1.
unsafe fn round_trips(layout: &SmeLayout) -> (bool, bool, bool) {
    let n = layout.size();
    let both = SVCR_SM | SVCR_ZA;
    // SAFETY: the three areas are distinct statics only this proof touches
    // (this fn contract); each slice covers n <= AREA bytes of one.
    unsafe {
        let [pat, a, b] = &mut *core::ptr::addr_of_mut!(AREAS);
        for (i, byte) in pat.0[..n].iter_mut().enumerate() {
            *byte = (i % 251) as u8 + 1;
        }
        restore(pat.0.as_ptr(), layout, Saved { svcr: both, fpsr: FPSR, fpcr: 0 });
        let first = save(a.0.as_mut_ptr(), layout);
        let held = first == (Saved { svcr: both, fpsr: FPSR, fpcr: 0 }) && a.0[..n] == pat.0[..n];

        b.0[..n].fill(0xa5);
        // Entering both modes again zeroes Z, P, ZA and ZT0.
        super::sme::enter(both);
        save(b.0.as_mut_ptr(), layout);
        let zeroed = b.0[..n].iter().all(|&x| x == 0);

        restore(a.0.as_ptr(), layout, first);
        save(b.0.as_mut_ptr(), layout);
        (held, zeroed, b.0[..n] == pat.0[..n])
    }
}
