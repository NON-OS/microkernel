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
//! Q4_K scales and minimums unpacked four bytes at a time are those the
//! format byte-by-byte rule gives, for every byte value in every place.

use super::q4_k::scales_mins;

/// The rule of the format, a byte at a time.
fn by_byte(s: &[u8]) -> ([u8; 8], [u8; 8]) {
    let (mut sc, mut mn) = ([0u8; 8], [0u8; 8]);
    for j in 0..8 {
        if j < 4 {
            sc[j] = s[j] & 63;
            mn[j] = s[j + 4] & 63;
        } else {
            sc[j] = (s[j + 4] & 0xf) | ((s[j - 4] >> 6) << 4);
            mn[j] = (s[j + 4] >> 4) | ((s[j] >> 6) << 4);
        }
    }
    (sc, mn)
}

#[test]
fn words_unpack_as_bytes_do() {
    let mut x = 101u64;
    for k in 0..2_000_000u32 {
        x = crate::sample::splitmix64(x);
        let y = crate::sample::splitmix64(x);
        let mut s = [0u8; 12];
        s[..8].copy_from_slice(&x.to_le_bytes());
        s[8..].copy_from_slice(&y.to_le_bytes()[..4]);
        // Every byte value in every place, then random blocks.
        if k < 12 * 256 {
            s[(k / 256) as usize] = (k % 256) as u8;
        }
        assert_eq!(scales_mins(&s), by_byte(&s), "{s:?}");
    }
}
