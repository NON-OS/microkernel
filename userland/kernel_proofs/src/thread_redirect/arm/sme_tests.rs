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

//! The SME half of the held context of a redirect: delivery moves the thread
//! area Box, what it holds and TPIDR2_EL0 out of its slot, op 2 moves them
//! back, and neither allocates or frees.

use super::context::FpSimdContext;
use super::sme_layout::Saved;
use super::sme_slot::{SmeHeld, SmeSlot};
use crate::proofs::proofs_4::ipc_wipe::watch::allocs_during;

const SAVED: Saved = Saved { svcr: 0b11, fpsr: 0x1F, fpcr: 0x0080_0000 };

/// A thread mid-SME, as `out` leaves it: an area holding live state.
fn mid_sme() -> (SmeSlot, *mut u8) {
    let mut s = SmeSlot::zeroed();
    let area = s.area();
    (s.saved, s.live, s.tpidr2) = (SAVED, true, 0x7F00_1230);
    (s, area)
}

#[test]
fn delivery_moves_the_area_and_tpidr2_out_and_op_2_moves_them_back() {
    let (mut s, area) = mid_sme();
    let mut held = SmeHeld::empty();
    let (n, ()) = allocs_during(|| s.give(&mut held));
    assert_eq!(n, 0, "the tick allocated");
    assert_eq!((held.saved, held.live, held.tpidr2), (SAVED, true, 0x7F00_1230));
    assert_eq!((s.live, s.tpidr2), (false, 0), "the handler starts with ZA off");
    // The first SME use of the handler grows it a new area.
    let mine = s.area();
    assert_ne!(mine, area, "the thread's area went with the held context");
    // What the handler left, after the discard of op 2: its own TPIDR2_EL0.
    (s.saved, s.tpidr2) = (Saved::default(), 0xDEAD);
    let (n, ()) = allocs_during(|| s.take_back(&mut held));
    assert_eq!(n, 0, "op 2 allocated");
    assert_eq!((s.saved, s.live, s.tpidr2), (SAVED, true, 0x7F00_1230));
    let (n, back) = allocs_during(|| s.area());
    assert_eq!((n, back), (0, area), "the same Box came back, not a copy");
    assert_eq!((held.live, held.tpidr2), (false, 0));
}

#[test]
fn the_handlers_area_waits_in_the_held_context_for_the_next_delivery() {
    let (mut s, area) = mid_sme();
    let mut held = SmeHeld::empty();
    s.give(&mut held);
    let handlers = s.area();
    s.take_back(&mut held);
    // A second delivery gives the thread the old area of the handler, freeing
    // nothing on the tick.
    let (n, ()) = allocs_during(|| s.give(&mut held));
    assert_eq!(n, 0);
    let (n, now) = allocs_during(|| s.area());
    assert_eq!((n, now), (0, handlers));
    s.take_back(&mut held);
    assert_eq!(s.area(), area);
}

#[test]
fn a_thread_that_never_used_sme_hands_over_nothing() {
    let mut s = SmeSlot::zeroed();
    let mut held = SmeHeld::empty();
    let (n, ()) = allocs_during(|| {
        s.give(&mut held);
        s.take_back(&mut held);
    });
    assert_eq!(n, 0);
    assert_eq!((s.live, s.tpidr2, held.live), (false, 0, false));
}

/// The clean unit of the handler is this context: FPCR 0, FPSR 0, every Q zero.
#[test]
fn the_clean_context_has_fpcr_and_fpsr_zero() {
    let c = FpSimdContext::zeroed();
    assert_eq!((c.fpcr, c.fpsr), (0, 0));
    assert!(c.q.iter().all(|&q| q == 0));
    assert_eq!(core::mem::size_of::<FpSimdContext>(), 528);
}

/// keep_into and give_back clone this context on the tick path: it owns no
/// heap, so its clone is a copy and dropping the one it replaces frees nothing.
#[test]
fn the_context_clones_without_the_heap() {
    assert!(!core::mem::needs_drop::<FpSimdContext>());
    let mut c = FpSimdContext::zeroed();
    c.q[31] = u128::MAX;
    let (n, d) = allocs_during(|| c.clone());
    assert_eq!((n, d.q[31]), (0, u128::MAX));
}
