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

//! The save slots of MkThreadRedirect: delivery (take, the save, remark, the
//! dropped count) and resume make no allocation, every slot being made at
//! mark time; and the marks, drops and frees add up.

use super::slots::Slots;
use crate::proofs::proofs_4::ipc_wipe::watch::allocs_during;

type Area = [u8; 512];
type Table = Slots<[u64; 4], Area>;

fn marked(tids: &[u32]) -> Table {
    let mut s = Table::new();
    for &t in tids {
        assert!(s.mark(t, || Some(Box::new([0; 512]))).is_some());
    }
    s
}

#[test]
fn delivery_and_resume_allocate_nothing() {
    let (made, mut s) = allocs_during(|| marked(&[7, 8, 9]));
    assert!(made >= 3, "the count sees each slot made at mark time: {made}");
    let (n, ()) = allocs_during(|| {
        let slot = s.take(7).expect("marked");
        slot.fpu[0] = 0xAA;
        slot.held = Some([1, 2, 3, 4]);
        let _ = s.take(8).expect("marked");
        let _ = s.mark(8, || None);
        let _ = s.take(9).expect("marked");
        s.drop_taken();
        assert!(s.take(7).is_none(), "the mark went with the delivery");
        let (ctx, fpu) = s.resume(7).expect("held");
        assert_eq!((ctx, fpu[0]), ([1, 2, 3, 4], 0xAA));
    });
    assert_eq!(n, 0, "the tick and resume paths allocated");
    assert!(s.marked(8) && !s.marked(9) && s.any());
    assert_eq!(s.dropped(), 1);
}

#[test]
fn a_slot_is_made_once_and_a_second_mark_makes_none() {
    let mut s = Table::new();
    let mut made = 0;
    for _ in 0..3 {
        let _ = s.mark(5, || {
            made += 1;
            Some(Box::new([0; 512]))
        });
    }
    assert_eq!(made, 1);
    let _ = s.take(5);
    let (n, m) = allocs_during(|| s.mark(5, || unreachable!("the slot exists")));
    assert!(m.is_some());
    assert_eq!(n, 0, "marking a thread that has a slot");
}

#[test]
fn a_mark_on_a_held_slot_is_dropped_and_counted() {
    let mut s = marked(&[3]);
    s.take(3).expect("marked").held = Some([9; 4]);
    assert!(s.pending(3));
    let _ = s.mark(3, || unreachable!());
    assert!(s.take(3).is_none(), "a held context is never overwritten");
    assert_eq!(s.dropped(), 1);
    assert!(!s.any() && s.pending(3));
}

#[test]
fn an_unmarked_or_unknown_thread_is_never_taken() {
    let mut s = marked(&[1]);
    assert!(s.take(2).is_none());
    assert!(s.mark(2, || None).is_none(), "no memory, so no slot and no mark");
    assert!(!s.marked(2) && !s.has(2));
    let _ = s.take(1);
    assert!(s.take(1).is_none() && !s.any());
    assert!(s.resume(1).is_none(), "nothing held, nothing to resume");
}

#[test]
fn forget_takes_the_slot_and_its_mark() {
    let mut s = marked(&[1, 2]);
    assert!(s.forget(1).is_some_and(|slot| slot.marked));
    assert!(s.any());
    assert!(s.forget(2).is_some());
    assert!(!s.any() && s.forget(2).is_none());
}
