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

//! The kernel secure_zero (src/crypto/core/api/memory.rs, included by
//! #[path]): every byte of the slice it is given is zero after it, and no
//! byte outside that slice changes, whatever the slice held and wherever in
//! a larger buffer it lies.

use crate::crypto::memory::secure_zero;

/// A buffer of `n` bytes no two neighbours of which are equal, none zero.
fn filled(n: usize) -> Vec<u8> {
    (0..n).map(|i| (i % 255) as u8 + 1).collect()
}

#[test]
fn every_length_up_to_a_page_is_zeroed() {
    for n in 0..=4096 {
        let mut buf = filled(n);
        secure_zero(&mut buf);
        assert!(buf.iter().all(|&b| b == 0), "length {n}");
    }
}

#[test]
fn only_the_given_window_of_a_larger_buffer_changes() {
    let whole = filled(96);
    for start in 0..32 {
        for len in 0..=64 {
            let mut buf = whole.clone();
            secure_zero(&mut buf[start..start + len]);
            assert!(buf[start..start + len].iter().all(|&b| b == 0), "{start}+{len}");
            assert_eq!(buf[..start], whole[..start], "before {start}+{len}");
            assert_eq!(buf[start + len..], whole[start + len..], "after {start}+{len}");
        }
    }
}

#[test]
fn an_all_ones_key_is_wiped() {
    let mut key = [0xFFu8; 32];
    secure_zero(&mut key);
    assert_eq!(key, [0u8; 32]);
}
