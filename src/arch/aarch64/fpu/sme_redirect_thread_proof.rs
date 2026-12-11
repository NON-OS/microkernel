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

//! Boot proof (nonos-proof-sme): the redirect of a thread, mark to op 2, in real
//! slots. The thread patterns Z (Q its low 128 bits), P, ZA, ZT0, SVCR,
//! TPIDR2_EL0, FPSR, FPCR; the handler finds them clean, uses SME, and
//! after op 2 every byte must be the thread again.

use super::context::FpSimdContext;
use super::guest::put_slot;
use super::held::{blank, give_back_slot, keep_slot, HeldFpu};
use super::save::save as fp_save;
use super::slot::FpSimdSlot;
use super::sme::{restore, save, Saved};
use super::sme_layout::{SmeLayout, SVCR_SM, SVCR_ZA};
use super::sme_open::{close, smfr0};
use super::sme_proof::{ok, AREAS};
use super::sme_switch::first_use;
use super::sme_switch_proof::tpidr2;
use crate::process::redirect::slots::Slots;
use crate::sys::serial::Line;

/// A thread id of the slots of the proof, which no task shares.
const TID: u32 = 0x5e_0001;
const TP_THREAD: u64 = 0x7e7e_0005;
const TP_HANDLER: u64 = 0x7f7f_0006;
/// FPSR QC, IXC, DZC and IOC, and the RMode of FPCR towards plus infinity:
/// neither is what entering or leaving streaming mode leaves there.
const THREAD: Saved = Saved { svcr: SVCR_SM | SVCR_ZA, fpsr: 0x0800_0013, fpcr: 0x0040_0000 };
/// The handler: OFC and UFC, and the FZ of FPCR.
const HANDLER: Saved = Saved { svcr: SVCR_SM | SVCR_ZA, fpsr: 0x0c, fpcr: 0x0100_0000 };

/// The redirect slots of the proof, of the type the threads use of a process.
type Marks = Slots<(), HeldFpu>;

pub(super) fn run(layout: &SmeLayout) {
    let (mut t, mut slots, mut line) = (FpSimdSlot::zeroed(), Slots::new(), Line::new());
    line.str(b"[SME-REDIRECT] thread:");
    // SAFETY: the boot CPU alone runs the proof, once, after the slot
    // redirect is done with the areas; each is AREA bytes, 16-aligned.
    unsafe { thread(layout, &mut t, &mut slots, &mut line) };
    slots.forget(TID);
    tpidr2(Some(0));
    super::disable();
    line.end();
}

/// `name` and yes or no into the line; `b` back, to stop on: a step that
/// stops leaves the line short of the fields the checker wants.
fn said(line: &mut Line, name: &[u8], b: bool) -> bool {
    line.str(name).str(ok(b));
    b
}

/// # Safety
/// As `run` says of the areas.
unsafe fn thread(l: &SmeLayout, t: &mut FpSimdSlot, slots: &mut Marks, out: &mut Line) {
    let (n, z, mut seen) = (l.size(), l.zt0(), FpSimdContext::zeroed());
    // SAFETY: the areas are statics only the proof touches (this fn
    // contract); `first_use` opened SME and FP/SIMD before each load and
    // each Q move; each SME move covers `l`, which fits an area; `close`
    // runs after `save` has left the SVCR 0.
    unsafe {
        let [pt, ph, check] = &mut *core::ptr::addr_of_mut!(AREAS);
        for i in 0..n {
            pt.0[i] = (i % 227) as u8 + 11;
            ph.0[i] = (i % 223) as u8 + 13;
        }
        // The half of the system call: the mark makes the held context, so the
        // tick has nothing to allocate.
        if !said(out, b" marked=", slots.mark(TID, blank).is_some()) || !first_use(t) {
            return;
        }
        restore(pt.0.as_ptr(), l, THREAD);
        tpidr2(Some(TP_THREAD));
        // The half of the tick, in the order of on_user_tick: take, keep, clean.
        let Some(slot) = slots.take(TID) else { return };
        keep_slot(t, &mut slot.fpu);
        slot.held = Some(());
        put_slot(t, &FpSimdContext::zeroed());
        fp_save(&mut seen);
        let clean = !t.sme.open && tpidr2(None) == 0 && (seen.fpsr, seen.fpcr) == (0, 0);
        said(out, b" entry-clean=", clean && seen.q.iter().all(|&q| q == 0));
        if !said(out, b" handler-sme=", first_use(t)) {
            return;
        }
        restore(ph.0.as_ptr(), l, HANDLER);
        tpidr2(Some(TP_HANDLER));
        // Op 2. Q by STP where FA64 makes it legal in streaming mode, else Z.
        let Some(((), fpu)) = slots.resume(TID) else { return };
        give_back_slot(t, fpu);
        let (tp, fa64) = (tpidr2(None) == TP_THREAD, smfr0() >> 63 == 1);
        if fa64 {
            fp_save(&mut seen);
        }
        let ctl = save(check.0.as_mut_ptr(), l) == THREAD;
        let q = (0..32).all(|i| {
            let z: [u8; 16] = core::array::from_fn(|b| check.0[i * l.svl + b]);
            (if fa64 { seen.q[i].to_le_bytes() } else { z }) == pt.0[i * l.svl..][..16]
        });
        close();
        said(out, b" z-p-za=", check.0[..z] == pt.0[..z]);
        if l.sme2 {
            said(out, b" zt0=", check.0[z..n] == pt.0[z..n]);
        } else {
            out.str(b" zt0=none");
        }
        said(out, b" q=", q);
        said(out, b" svcr-fpsr-fpcr=", ctl);
        said(out, b" tpidr2=", tp);
    }
}
