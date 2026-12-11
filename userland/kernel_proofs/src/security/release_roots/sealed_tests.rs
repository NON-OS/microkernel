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

//! The kept list of release roots (sealed_rule.rs): read whole or not at
//! all, so one entry out of shape loads none of it.

use super::release_rule::{Pin, MAX_RELEASE};
use super::sealed_rule::{after_restore, decode, encode, BODY_LEN, ENTRY_LEN, MAGIC};

const CEILING: u64 = 1 | 1 << 3 | 1 << 4 | 1 << 6;

fn printable(raw: &[u8]) -> bool {
    raw.iter().all(|b| (b' '..=b'~').contains(b) && *b != b'"' && *b != b'\\')
}

fn entry(i: u8) -> ([u8; 32], Pin) {
    let mut app = [0u8; 32];
    app[..3].copy_from_slice(b"app");
    ([i + 1; 32], Pin { caps: CEILING, release: u64::from(i) << 40, app, app_len: 3 })
}

fn list(n: u8) -> Vec<([u8; 32], Pin)> {
    (0..n).map(entry).collect()
}

#[test]
fn every_list_up_to_the_table_reads_back_exactly() {
    assert_eq!(BODY_LEN, 17 + 12 * 81);
    for n in 0..=MAX_RELEASE as u8 {
        let generation = u64::from(n) << 33 | 5;
        let body = encode(generation, &list(n)).unwrap();
        let kept = decode(&body, CEILING, printable).unwrap();
        assert_eq!(kept.n, n as usize);
        assert_eq!(kept.generation, generation);
        assert_eq!(&kept.roots[..kept.n], &list(n)[..]);
    }
    assert!(encode(1, &list(MAX_RELEASE as u8 + 1)).is_none());
}

#[test]
fn any_byte_out_of_shape_loads_none_of_the_list() {
    let good = encode(9, &list(4)).unwrap();
    let refused = |f: &dyn Fn(&mut [u8])| {
        let mut b = good;
        f(&mut b);
        decode(&b, CEILING, printable).is_none()
    };
    let at = |i: usize, off: usize| 17 + i * ENTRY_LEN + off;
    assert!(refused(&|b| b[0] ^= 1), "magic");
    assert!(refused(&|b| b[16] = 13), "count past the releases");
    assert!(refused(&|b| b[16] = 3), "a used entry past the count");
    assert!(refused(&|b| b[at(5, 0)] = 1), "an unused entry not zero");
    assert!(refused(&|b| b[at(2, 0)..at(2, 32)].fill(0)), "a zero root");
    assert!(refused(&|b| b[at(3, 0)..at(3, 32)].fill(1)), "a repeated root");
    assert!(refused(&|b| b[at(1, 34)] = 1), "caps past the ceiling");
    assert!(refused(&|b| b[at(0, 48)] = 0), "an empty name");
    assert!(refused(&|b| b[at(0, 48)] = 33), "a name past its bound");
    assert!(refused(&|b| b[at(0, 49 + 4)] = b'x'), "a byte after the name");
    assert!(refused(&|b| b[at(0, 49)] = b'"'), "a quote in the name");
    assert!(decode(&good[..BODY_LEN - 1], CEILING, printable).is_none(), "short");
    assert_eq!(&good[..8], MAGIC);
}

#[test]
fn the_generation_reads_back_and_a_restore_never_lowers_it() {
    for g in [0, 1, 7, u64::MAX] {
        let body = encode(g, &list(2)).unwrap();
        assert_eq!(decode(&body, CEILING, printable).unwrap().generation, g);
    }
    assert_eq!(after_restore(3, 9), 9, "a list sealed after the restore is later");
    assert_eq!(after_restore(9, 3), 9, "an earlier list lowers nothing");
    assert_eq!(after_restore(5, 5), 5);
}
