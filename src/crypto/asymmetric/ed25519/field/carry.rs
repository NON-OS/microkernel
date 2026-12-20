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

use super::types::Fe;

// ref10 carry chain: brings ten product sums of at most 2^62 back to limbs of
// 26 and 25 bits, folding the carry out of limb 9 into limb 0 times 19.
pub(super) fn fe_carry(c: [i64; 10]) -> Fe {
    let mut c0 = c[0];
    let mut c1 = c[1];
    let mut c2 = c[2];
    let mut c3 = c[3];
    let mut c4 = c[4];
    let mut c5 = c[5];
    let mut c6 = c[6];
    let mut c7 = c[7];
    let mut c8 = c[8];
    let mut c9 = c[9];

    let mut carry: i64;
    carry = (c0 + (1 << 25)) >> 26;
    c1 += carry;
    c0 -= carry << 26;
    carry = (c4 + (1 << 25)) >> 26;
    c5 += carry;
    c4 -= carry << 26;
    carry = (c1 + (1 << 24)) >> 25;
    c2 += carry;
    c1 -= carry << 25;
    carry = (c5 + (1 << 24)) >> 25;
    c6 += carry;
    c5 -= carry << 25;
    carry = (c2 + (1 << 25)) >> 26;
    c3 += carry;
    c2 -= carry << 26;
    carry = (c6 + (1 << 25)) >> 26;
    c7 += carry;
    c6 -= carry << 26;
    carry = (c3 + (1 << 24)) >> 25;
    c4 += carry;
    c3 -= carry << 25;
    carry = (c7 + (1 << 24)) >> 25;
    c8 += carry;
    c7 -= carry << 25;
    carry = (c4 + (1 << 25)) >> 26;
    c5 += carry;
    c4 -= carry << 26;
    carry = (c8 + (1 << 25)) >> 26;
    c9 += carry;
    c8 -= carry << 26;
    carry = (c9 + (1 << 24)) >> 25;
    c0 += carry * 19;
    c9 -= carry << 25;

    carry = (c0 + (1 << 25)) >> 26;
    c1 += carry;
    c0 -= carry << 26;

    Fe([
        c0 as i32, c1 as i32, c2 as i32, c3 as i32, c4 as i32, c5 as i32, c6 as i32, c7 as i32,
        c8 as i32, c9 as i32,
    ])
}
