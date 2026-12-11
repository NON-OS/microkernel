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

//! A recorded typing session over the real client and server shows no
//! length signal and no key timing (docs/nsh/nsh-v1-wire-pace.md). The
//! client sends through its pacer on a 1 ms clock; the host echoes every
//! key, as a terminal does. Every session frame either side sends while
//! the person types is one length, and two recordings with different
//! text and different key timings, but the same first and last key,
//! put the same frames on the wire at the same times.

use crate::kit::paced::recorded;
use nsh_wire::{pad::BUCKETS, TAG_LEN};

#[test]
fn every_frame_while_typing_is_one_length() {
    let keys: Vec<(u64, &[u8])> = vec![
        (0, b"l"),
        (140, b"s"),
        (230, b" "),
        (610, b"-"),
        (690, b"l"),
        (705, b"a"),
        (1300, b"\r"),
    ];
    let seen = recorded(&keys, true);
    let small = BUCKETS[0] + TAG_LEN;
    assert!(seen.len() > 100, "a frame each way on every tick: {}", seen.len());
    assert!(seen.iter().all(|f| f.1 == small), "{:?}", seen.iter().find(|f| f.1 != small));
    let (up, down) =
        (seen.iter().filter(|f| f.0 == '>').count(), seen.iter().filter(|f| f.0 == '<').count());
    assert_eq!(up, down, "the server answers each client frame with one frame");
}

#[test]
fn what_is_typed_and_when_leave_no_mark_on_the_wire() {
    let a: Vec<(u64, &[u8])> = vec![(0, b"l"), (140, b"s"), (230, b"\r"), (900, b"x")];
    let b: Vec<(u64, &[u8])> = vec![
        (0, b"c"),
        (20, b"a"),
        (21, b"t"),
        (500, b" "),
        (501, b"/"),
        (777, b"e"),
        (900, b"\r"),
    ];
    assert_eq!(recorded(&a, true), recorded(&b, true));
}

#[test]
fn without_the_pacer_the_same_two_recordings_differ() {
    // The control: sent as typed, the keys mark the wire, so the test above
    // can tell.
    let a: Vec<(u64, &[u8])> = vec![(0, b"l"), (140, b"s"), (230, b"\r"), (900, b"x")];
    let b: Vec<(u64, &[u8])> = vec![(0, b"c"), (20, b"a"), (900, b"\r")];
    assert_ne!(recorded(&a, false), recorded(&b, false));
}
