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

// The scalar checks and the word lookup without branches on their values
// give what the branching versions gave: the order compare and the sum mod
// n against big integers on the edges and on random values, and the word
// index of every word in three cases and of words not in the list.

use nonos_hd::bip32::{add_mod_n, is_valid_scalar, ORDER};
use nonos_hd::bip39::word_index;
use nonos_hd::ENGLISH_WORDLIST;

fn int(b: &[u8; 32]) -> [u128; 2] {
    let mut hi = [0u8; 16];
    let mut lo = [0u8; 16];
    hi.copy_from_slice(&b[..16]);
    lo.copy_from_slice(&b[16..]);
    [u128::from_be_bytes(hi), u128::from_be_bytes(lo)]
}

fn bytes(x: [u128; 2]) -> [u8; 32] {
    let mut b = [0u8; 32];
    b[..16].copy_from_slice(&x[0].to_be_bytes());
    b[16..].copy_from_slice(&x[1].to_be_bytes());
    b
}

/// (a + b) mod n by 256-bit integers in two halves, a and b below 2^256.
fn reference(a: &[u8; 32], b: &[u8; 32]) -> [u8; 32] {
    let (a, b, n) = (int(a), int(b), int(&ORDER));
    let (lo, c) = a[1].overflowing_add(b[1]);
    let (hi, c1) = a[0].overflowing_add(b[0]);
    let (hi, c2) = hi.overflowing_add(c as u128);
    let carry = c1 || c2;
    let ge = carry || (hi, lo) >= (n[0], n[1]);
    if !ge {
        return bytes([hi, lo]);
    }
    let (lo2, br) = lo.overflowing_sub(n[1]);
    let hi2 = hi.wrapping_sub(n[0]).wrapping_sub(br as u128);
    bytes([hi2, lo2])
}

fn edges() -> Vec<[u8; 32]> {
    let n = int(&ORDER);
    let mut v = vec![[0u8; 32], [0xff; 32], ORDER, bytes([0, 1])];
    for d in 1..4u128 {
        v.push(bytes([n[0], n[1] - d]));
        v.push(bytes([n[0], n[1] + d]));
    }
    let mut s = 0x9e37_79b9_7f4a_7c15u64;
    for _ in 0..400 {
        let mut b = [0u8; 32];
        for x in b.iter_mut() {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            *x = s as u8;
        }
        v.push(b);
    }
    v
}

#[test]
fn the_scalar_checks_match_big_integers() {
    let n = int(&ORDER);
    let all = edges();
    for a in &all {
        let x = int(a);
        assert_eq!(is_valid_scalar(a), x != [0, 0] && (x[0], x[1]) < (n[0], n[1]), "{a:?}");
    }
    let valid: Vec<_> = all.iter().filter(|a| is_valid_scalar(a)).collect();
    for a in &valid {
        for b in &all {
            assert_eq!(add_mod_n(a, b), reference(a, b));
        }
    }
}

#[test]
fn every_word_is_found_in_any_case_and_no_other() {
    for (i, w) in ENGLISH_WORDLIST.iter().enumerate() {
        assert_eq!(word_index(w.as_bytes()), Some(i as u16));
        assert_eq!(word_index(w.to_uppercase().as_bytes()), Some(i as u16));
        let mixed: String = w
            .chars()
            .enumerate()
            .map(|(k, c)| if k % 2 == 0 { c.to_ascii_uppercase() } else { c })
            .collect();
        assert_eq!(word_index(mixed.as_bytes()), Some(i as u16));
        assert_eq!(
            word_index(format!("{w}s").as_bytes()).map(|j| ENGLISH_WORDLIST[j as usize]),
            ENGLISH_WORDLIST.iter().find(|x| **x == format!("{w}s")).copied()
        );
        assert_eq!(
            word_index(&w.as_bytes()[..w.len() - 1]).map(|j| ENGLISH_WORDLIST[j as usize].len()),
            ENGLISH_WORDLIST
                .iter()
                .find(|x| x.as_bytes() == &w.as_bytes()[..w.len() - 1])
                .map(|x| x.len())
        );
    }
    for bad in ["", "abandonx", "zzzzzzzzz", "abandonabandon", "ab\u{0}ndon"] {
        assert_eq!(word_index(bad.as_bytes()), None, "{bad}");
    }
}
