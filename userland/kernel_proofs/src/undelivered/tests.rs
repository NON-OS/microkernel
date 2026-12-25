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

use super::shelf::{Kept, Shelf};

const KEY: usize = 0xA0;
const T: u32 = 7;
const EP: u32 = 3;
const OBJ: u64 = 0x1_0005;
const RECV: u16 = 1 << 1;
const ALL: u16 = 0xFF;

#[test]
fn a_message_that_could_not_be_written_comes_back_once() {
    let mut s: Shelf<u32> = Shelf::new();
    s.keep(KEY, T, EP, OBJ, Kept::Got(41));
    s.keep(KEY, T, EP, OBJ, Kept::Got(42));
    assert_eq!(
        s.take(KEY, T, EP, Some((OBJ, ALL)), RECV),
        Some(Kept::Got(41)),
        "the first, not replaced"
    );
    assert_eq!(s.take(KEY, T, EP, Some((OBJ, ALL)), RECV), None, "once");
}

#[test]
fn bits_kept_twice_are_joined() {
    let mut s: Shelf<u32> = Shelf::new();
    s.keep(KEY, T, EP, OBJ, Kept::Bits(0b001));
    s.keep(KEY, T, EP, OBJ, Kept::Bits(0b100));
    assert_eq!(s.take(KEY, T, EP, Some((OBJ, ALL)), RECV), Some(Kept::Bits(0b101)));
}

#[test]
fn only_the_same_thread_slot_object_and_process_get_it() {
    let mut s: Shelf<u32> = Shelf::new();
    let kept = |s: &mut Shelf<u32>| s.keep(KEY, T, EP, OBJ, Kept::Got(9));
    kept(&mut s);
    assert_eq!(s.take(KEY, T, EP + 1, Some((OBJ, ALL)), RECV), None, "another slot");
    assert_eq!(s.take(KEY, T + 1, EP, Some((OBJ, ALL)), RECV), None, "another thread");
    assert_eq!(s.take(KEY, T, EP, Some((OBJ, ALL)), RECV), Some(Kept::Got(9)));
    kept(&mut s);
    assert_eq!(
        s.take(KEY, T, EP, Some((OBJ + 1, ALL)), RECV),
        None,
        "the slot names another object now"
    );
    assert_eq!(s.take(KEY, T, EP, Some((OBJ, ALL)), RECV), None, "and it was dropped");
    kept(&mut s);
    assert_eq!(s.take(KEY, T, EP, None, RECV), None, "the slot is empty now");
    kept(&mut s);
    assert_eq!(
        s.take(KEY + 1, T, EP, Some((OBJ, ALL)), RECV),
        None,
        "a new process at the reused id"
    );
    s.keep(KEY + 1, T, EP, OBJ, Kept::Bits(1));
    kept(&mut s);
    assert_eq!(
        s.take(KEY, T, EP, Some((OBJ, ALL)), RECV),
        Some(Kept::Got(9)),
        "a new process's entry replaces the old"
    );
}

#[test]
fn an_ended_thread_keeps_nothing() {
    let mut s: Shelf<u32> = Shelf::new();
    s.keep(KEY, T, EP, OBJ, Kept::Got(1));
    s.keep(KEY, T, EP + 1, OBJ + 1, Kept::Bits(2));
    s.keep(KEY, T + 1, EP, OBJ, Kept::Got(3));
    s.forget(T);
    assert_eq!(s.take(KEY, T, EP, Some((OBJ, ALL)), RECV), None);
    assert_eq!(s.take(KEY, T, EP + 1, Some((OBJ + 1, ALL)), RECV), None);
    assert_eq!(s.take(KEY, T + 1, EP, Some((OBJ, ALL)), RECV), Some(Kept::Got(3)));
}

#[test]
fn a_slot_without_the_right_to_receive_gets_nothing() {
    let mut s: Shelf<u32> = Shelf::new();
    s.keep(KEY, T, EP, OBJ, Kept::Got(5));
    assert_eq!(s.take(KEY, T, EP, Some((OBJ, ALL & !RECV)), RECV), None, "same object, no RECV");
    assert_eq!(s.take(KEY, T, EP, Some((OBJ, ALL)), RECV), None, "and it was dropped");
    s.keep(KEY, T, EP, OBJ, Kept::Got(6));
    assert_eq!(
        s.take(KEY, T, EP, Some((OBJ, RECV)), RECV),
        Some(Kept::Got(6)),
        "RECV alone is enough"
    );
}

const ENDPOINT: &str = include_str!("../../../../src/syscall/microkernel/capability/endpoint.rs");
const KEPT_OUT: &str = include_str!("../../../../src/syscall/microkernel/capability/kept_out.rs");

/// Every receive and wait goes through the shelf, both ways.
#[test]
fn receive_reply_receive_and_wait_keep_what_they_cannot_write() {
    let e: String = ENDPOINT.split_whitespace().collect();
    assert_eq!(e.matches("received(&c,ep,land,").count(), 2);
    assert_eq!(e.matches("hand_over(&c,ep,g,info,").count(), 2);
    assert!(e.contains("letbits=waited(&c,n,until,polled)?;hand_bits(&c,n,bits,out)"));
    assert!(!e.contains("calls::receive(") && !e.contains("calls::wait("), "no way round");
    let k: String = KEPT_OUT.split_whitespace().collect();
    assert!(k.contains("ifout.is_err(){keep(c,ep,Kept::Got(g));}"));
    assert!(
        k.contains("matchtake(c,ep,RIGHT_RECV){") && k.contains("matchtake(c,n,RIGHT_WAIT){"),
        "the right asked"
    );
    assert!(k.contains("ifr.is_err(){keep(c,n,Kept::Bits(bits));}"));
}
