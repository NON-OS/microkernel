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

use super::carry::fe_carry;
use super::types::Fe;

// The sum of ten products. Every caller passes factors of at most 2^27 and
// 2^31, so each product fits in 2^58 and the sum in i64.
#[inline(always)]
fn dot(x: [i64; 10], y: [i64; 10]) -> i64 {
    x[0] * y[0]
        + x[1] * y[1]
        + x[2] * y[2]
        + x[3] * y[3]
        + x[4] * y[4]
        + x[5] * y[5]
        + x[6] * y[6]
        + x[7] * y[7]
        + x[8] * y[8]
        + x[9] * y[9]
}

pub(crate) fn fe_mul(a: &Fe, b: &Fe) -> Fe {
    let a0 = a.0[0] as i64;
    let a1 = a.0[1] as i64;
    let a2 = a.0[2] as i64;
    let a3 = a.0[3] as i64;
    let a4 = a.0[4] as i64;
    let a5 = a.0[5] as i64;
    let a6 = a.0[6] as i64;
    let a7 = a.0[7] as i64;
    let a8 = a.0[8] as i64;
    let a9 = a.0[9] as i64;
    let b0 = b.0[0] as i64;
    let b1 = b.0[1] as i64;
    let b2 = b.0[2] as i64;
    let b3 = b.0[3] as i64;
    let b4 = b.0[4] as i64;
    let b5 = b.0[5] as i64;
    let b6 = b.0[6] as i64;
    let b7 = b.0[7] as i64;
    let b8 = b.0[8] as i64;
    let b9 = b.0[9] as i64;
    let b1_19 = b1 * 19;
    let b2_19 = b2 * 19;
    let b3_19 = b3 * 19;
    let b4_19 = b4 * 19;
    let b5_19 = b5 * 19;
    let b6_19 = b6 * 19;
    let b7_19 = b7 * 19;
    let b8_19 = b8 * 19;
    let b9_19 = b9 * 19;
    let a1_2 = a1 * 2;
    let a3_2 = a3 * 2;
    let a5_2 = a5 * 2;
    let a7_2 = a7 * 2;
    let a9_2 = a9 * 2;

    // ref10: limb k of the product sums a_i b_j over i + j = k, with 19 for a
    // wrap past 2^255 and 2 where both limbs are odd.
    let c0 = dot(
        [a0, a1_2, a2, a3_2, a4, a5_2, a6, a7_2, a8, a9_2],
        [b0, b9_19, b8_19, b7_19, b6_19, b5_19, b4_19, b3_19, b2_19, b1_19],
    );
    let c1 = dot(
        [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9],
        [b1, b0, b9_19, b8_19, b7_19, b6_19, b5_19, b4_19, b3_19, b2_19],
    );
    let c2 = dot(
        [a0, a1_2, a2, a3_2, a4, a5_2, a6, a7_2, a8, a9_2],
        [b2, b1, b0, b9_19, b8_19, b7_19, b6_19, b5_19, b4_19, b3_19],
    );
    let c3 = dot(
        [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9],
        [b3, b2, b1, b0, b9_19, b8_19, b7_19, b6_19, b5_19, b4_19],
    );
    let c4 = dot(
        [a0, a1_2, a2, a3_2, a4, a5_2, a6, a7_2, a8, a9_2],
        [b4, b3, b2, b1, b0, b9_19, b8_19, b7_19, b6_19, b5_19],
    );
    let c5 = dot(
        [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9],
        [b5, b4, b3, b2, b1, b0, b9_19, b8_19, b7_19, b6_19],
    );
    let c6 = dot(
        [a0, a1_2, a2, a3_2, a4, a5_2, a6, a7_2, a8, a9_2],
        [b6, b5, b4, b3, b2, b1, b0, b9_19, b8_19, b7_19],
    );
    let c7 = dot(
        [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9],
        [b7, b6, b5, b4, b3, b2, b1, b0, b9_19, b8_19],
    );
    let c8 = dot(
        [a0, a1_2, a2, a3_2, a4, a5_2, a6, a7_2, a8, a9_2],
        [b8, b7, b6, b5, b4, b3, b2, b1, b0, b9_19],
    );
    let c9 =
        dot([a0, a1, a2, a3, a4, a5, a6, a7, a8, a9], [b9, b8, b7, b6, b5, b4, b3, b2, b1, b0]);

    fe_carry([c0, c1, c2, c3, c4, c5, c6, c7, c8, c9])
}

#[inline]
pub(crate) fn fe_sq(a: &Fe) -> Fe {
    fe_mul(a, a)
}
