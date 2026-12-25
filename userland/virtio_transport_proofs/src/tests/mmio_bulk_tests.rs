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

//! Ranges moved at once (`mmio/bulk.rs`): every byte of the range and no
//! other, at any start and length, word or not; nothing at all for a range
//! that leaves the window; and on a register window the same bytes as one
//! `r8` or `w8` each.

use crate::mmio::Mmio;

#[repr(align(4096))]
struct Page([u8; 4096]);

fn page() -> Box<Page> {
    Box::new(Page([0; 4096]))
}

/// The view `at..at + len` of `p`, plain or a register window.
fn view(p: &mut Page, at: usize, len: usize, registers: bool) -> Mmio {
    assert!(at + len <= p.0.len());
    // SAFETY: at..at + len lies inside the boxed page `p`, which outlives
    // every view the tests make of it.
    unsafe {
        let base = p.0.as_mut_ptr().add(at);
        if registers {
            Mmio::registers(base, len)
        } else {
            Mmio::new(base, len)
        }
    }
}

#[test]
fn a_range_moves_its_bytes_and_no_other_at_any_start_and_length() {
    for registers in [false, true] {
        for at in [0usize, 1, 3, 7, 8, 13] {
            for len in [0usize, 1, 7, 8, 9, 31, 64, 100] {
                let mut p = page();
                let r = view(&mut p, 0x100, 0x200, registers);
                let src: Vec<u8> = (0..len).map(|i| (i as u8).wrapping_mul(7) | 1).collect();
                assert!(r.write_bytes(at, &src));
                let held = &p.0[0x100 + at..0x100 + at + len];
                assert_eq!(held, &src[..], "{registers} {at} {len}");
                assert!(p.0[..0x100 + at].iter().all(|&b| b == 0), "written before");
                assert!(p.0[0x100 + at + len..].iter().all(|&b| b == 0), "written past");
                let mut back = vec![0u8; len];
                assert!(r.read_bytes(at, &mut back));
                assert_eq!(back, src);
                assert!(r.zero(at, len));
                assert!(p.0.iter().all(|&b| b == 0), "zeroed {registers} {at} {len}");
            }
        }
    }
}

#[test]
fn a_range_that_leaves_the_window_moves_nothing() {
    let mut p = page();
    p.0.iter_mut().for_each(|b| *b = 0xAA);
    let r = view(&mut p, 0x40, 0x40, false);
    let mut out = [0x55u8; 16];
    assert!(!r.read_bytes(0x38, &mut out), "straddles the end");
    assert_eq!(out, [0x55; 16], "nothing was copied out");
    assert!(!r.write_bytes(0x39, &[0; 8]));
    assert!(!r.zero(0x41, 0));
    assert!(!r.zero(usize::MAX - 2, 8), "the end would wrap");
    assert!(p.0.iter().all(|&b| b == 0xAA), "nothing was written");
    assert!(r.zero(0x40, 0), "an empty range at the end is inside");
}
