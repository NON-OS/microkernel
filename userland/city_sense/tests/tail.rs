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
//! The tail reader takes each line once: nothing on the first look, what
//! grew while the tail grows, what slid in once it is full, the same line
//! repeated as often as it was written, and a half-written line only once
//! it is whole.

use city_sense::tail::{Tail, HEAD, KEPT};

#[test]
fn growth_is_read_once_and_repeats_are_kept() {
    let mut t = Tail::new();
    let mut text = b"boot\n".to_vec();
    assert_eq!(t.fresh(&text), b"");
    text.extend_from_slice(b"x\nx\nhalf");
    assert_eq!(t.fresh(&text), b"x\nx\n");
    text.extend_from_slice(b" done\nx\n");
    assert_eq!(t.fresh(&text), b"half done\nx\n");
    assert_eq!(t.fresh(&text), b"");
}

/// A full tail: the head of the boot, then `ring` bytes of numbered lines from
/// `first` on.
fn full(first: usize) -> Vec<u8> {
    let mut out = vec![b'h'; HEAD - 1];
    out.push(b'\n');
    let mut n = first;
    while out.len() < KEPT {
        out.extend_from_slice(format!("line {n:08}\n").as_bytes());
        n += 1;
    }
    out.truncate(KEPT);
    out
}

#[test]
fn a_sliding_tail_is_read_from_where_it_left_off() {
    let mut t = Tail::new();
    t.fresh(&full(0));
    let next = full(100);
    let got = String::from_utf8(t.fresh(&next).to_vec()).unwrap();
    let lines: Vec<&str> = got.lines().collect();
    assert_eq!(lines.len(), 100, "exactly the hundred lines that slid in");
    assert!(lines.last().unwrap().starts_with("line "));
}

#[test]
fn a_place_slid_out_of_the_tail_takes_the_whole_ring() {
    let mut t = Tail::new();
    t.fresh(&full(0));
    let far = full(1_000_000);
    assert_eq!(t.fresh(&far).len(), far.iter().rposition(|b| *b == b'\n').unwrap() + 1 - HEAD);
}

#[test]
fn a_full_tail_after_a_look_with_no_whole_line_takes_the_whole_ring() {
    let mut t = Tail::new();
    assert_eq!(t.fresh(b"half a line"), b"", "nothing whole, nothing kept to find");
    let ring = full(0);
    let end = ring.iter().rposition(|b| *b == b'\n').unwrap() + 1;
    assert_eq!(t.fresh(&ring), &ring[HEAD..end]);
}
