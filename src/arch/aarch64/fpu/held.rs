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

//! A redirected thread FP, SIMD and SME state while its handler runs
//! (adr/0002-thread-redirect.md). Delivery runs the switch-out half on the
//! thread slot, so a thread in streaming mode or with ZA on is redirected
//! at once, and moves its SME area and TPIDR2_EL0 into the held context;
//! op 2 drops the SME state of the handler and runs the switch-in half on
//! what was held. Both run on the CPU of the thread with interrupts masked.

use alloc::boxed::Box;

use super::context::FpSimdContext;
use super::current::with_slot;
use super::save::save;
use super::slot::FpSimdSlot;
use super::sme_slot::SmeHeld;

/// The state a delivery keeps, in the redirect slot of the thread.
pub struct HeldFpu {
    simd: FpSimdContext,
    sme: SmeHeld,
}

/// An empty held context, made where allocating may happen (the mark, in
/// the system call); None when memory is short, so the mark is refused.
pub fn blank() -> Option<Box<HeldFpu>> {
    let layout = core::alloc::Layout::new::<HeldFpu>();
    // SAFETY: HeldFpu holds a 528-byte context, so the layout is nonzero.
    let p = unsafe { alloc::alloc::alloc(layout) }.cast::<HeldFpu>();
    if p.is_null() {
        return None;
    }
    // SAFETY: `p` is a fresh block from the global allocator with HeldFpu
    // layout; it is written whole before the Box takes it, so the Box owns
    // a valid value and frees it with that same layout.
    unsafe {
        p.write(HeldFpu { simd: FpSimdContext::zeroed(), sme: SmeHeld::empty() });
        Some(Box::from_raw(p))
    }
}

/// At delivery: the state of the thread into `h`, with no allocation. TPIDR2_EL0
/// is read first, then `out` stores Z, P, ZA and ZT0 and leaves streaming
/// mode, which the FP/SIMD save needs, then the area moves into `h`. The
/// thread is left with SME shut and TPIDR2_EL0 0, the ZA of AAPCS64 off.
pub fn keep_into(h: &mut HeldFpu) {
    let kept = crate::arch::run_without_interrupts(|| with_slot(|s| keep_slot(s, h)));
    if kept.is_none() {
        h.simd = FpSimdContext::zeroed();
    }
}

/// `keep_into` on a given slot, whose registers are the CPU now: the
/// the slots of boot proof go through the same steps a thread does.
pub(super) fn keep_slot(s: &mut FpSimdSlot, h: &mut HeldFpu) {
    super::sme_tpidr2::keep(s);
    super::sme_switch::out(s);
    if s.enabled {
        // SAFETY: the slot is enabled, so the unit is on and its registers
        // are those of this thread; `out` has left streaming mode, where this save
        // would be illegal.
        unsafe { save(&mut s.ctx) };
        s.valid = true;
    }
    h.simd = if s.valid { s.ctx.clone() } else { FpSimdContext::zeroed() };
    s.sme.give(&mut h.sme);
    super::sme_tpidr2::put(s);
}

/// At op 2: the SME state of the handler is discarded, never refused, and the
/// held state is put back as a switch-in puts a thread back: TPIDR2_EL0,
/// the FP/SIMD registers, then the SME state over them.
pub fn give_back(h: &mut HeldFpu) {
    crate::arch::run_without_interrupts(|| {
        with_slot(|s| give_back_slot(s, h));
    })
}

/// `give_back` on a given slot, as `keep_slot` is `keep_into`.
pub(super) fn give_back_slot(s: &mut FpSimdSlot, h: &mut HeldFpu) {
    super::sme_tpidr2::discard(s);
    s.sme.take_back(&mut h.sme);
    s.ctx.clone_from(&h.simd);
    s.valid = true;
    super::switch::in_slot(s);
}
