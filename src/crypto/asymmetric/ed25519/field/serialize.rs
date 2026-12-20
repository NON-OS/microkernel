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

//! Field elements read from 32 little-endian bytes (the top bit dropped),
//! and the byte loads the scalar code shares.

use super::types::Fe;

pub(crate) fn fe_frombytes(s: &[u8; 32]) -> Fe {
    let mut h0 = load4(&s[0..4]);
    let mut h1 = load3(&s[4..7]) << 6;
    let mut h2 = load3(&s[7..10]) << 5;
    let mut h3 = load3(&s[10..13]) << 3;
    let mut h4 = load3(&s[13..16]) << 2;
    let mut h5 = load4(&s[16..20]);
    let mut h6 = load3(&s[20..23]) << 7;
    let mut h7 = load3(&s[23..26]) << 5;
    let mut h8 = load3(&s[26..29]) << 4;
    let mut h9 = (load3(&s[29..32]) & 0x7fffff) << 2;

    let mut carry = (h9 + (1 << 24)) >> 25;
    h0 += carry * 19;
    h9 -= carry << 25;
    carry = (h1 + (1 << 24)) >> 25;
    h2 += carry;
    h1 -= carry << 25;
    carry = (h3 + (1 << 24)) >> 25;
    h4 += carry;
    h3 -= carry << 25;
    carry = (h5 + (1 << 24)) >> 25;
    h6 += carry;
    h5 -= carry << 25;
    carry = (h7 + (1 << 24)) >> 25;
    h8 += carry;
    h7 -= carry << 25;

    carry = (h0 + (1 << 25)) >> 26;
    h1 += carry;
    h0 -= carry << 26;
    carry = (h2 + (1 << 25)) >> 26;
    h3 += carry;
    h2 -= carry << 26;
    carry = (h4 + (1 << 25)) >> 26;
    h5 += carry;
    h4 -= carry << 26;
    carry = (h6 + (1 << 25)) >> 26;
    h7 += carry;
    h6 -= carry << 26;
    carry = (h8 + (1 << 25)) >> 26;
    h9 += carry;
    h8 -= carry << 26;

    Fe([
        h0 as i32, h1 as i32, h2 as i32, h3 as i32, h4 as i32, h5 as i32, h6 as i32, h7 as i32,
        h8 as i32, h9 as i32,
    ])
}

#[inline]
pub(crate) fn load3(s: &[u8]) -> i64 {
    (s[0] as i64) | ((s[1] as i64) << 8) | ((s[2] as i64) << 16)
}

#[inline]
pub(crate) fn load4(s: &[u8]) -> i64 {
    (s[0] as i64) | ((s[1] as i64) << 8) | ((s[2] as i64) << 16) | ((s[3] as i64) << 24)
}
