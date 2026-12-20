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

use super::arithmetic::{fe_mul, fe_sq};
use super::types::Fe;

// n squarings in a row, n at least 1.
fn fe_sq_n(a: &Fe, n: u32) -> Fe {
    let mut t = fe_sq(a);
    let mut i = 1;
    while i < n {
        t = fe_sq(&t);
        i += 1;
    }
    t
}

// The ref10 addition chain both powers share: z^11 and z^(2^250 - 1).
fn fe_pow_2_250(z: &Fe) -> (Fe, Fe) {
    let z2 = fe_sq(z);
    let z8 = fe_sq_n(&z2, 2);
    let z9 = fe_mul(&z8, z);
    let z11 = fe_mul(&z9, &z2);
    let z22 = fe_sq(&z11);
    let z_5_0 = fe_mul(&z22, &z9);
    let z_10_0 = fe_mul(&fe_sq_n(&z_5_0, 5), &z_5_0);
    let z_20_0 = fe_mul(&fe_sq_n(&z_10_0, 10), &z_10_0);
    let z_40_0 = fe_mul(&fe_sq_n(&z_20_0, 20), &z_20_0);
    let z_50_0 = fe_mul(&fe_sq_n(&z_40_0, 10), &z_10_0);
    let z_100_0 = fe_mul(&fe_sq_n(&z_50_0, 50), &z_50_0);
    let z_200_0 = fe_mul(&fe_sq_n(&z_100_0, 100), &z_100_0);
    let z_250_0 = fe_mul(&fe_sq_n(&z_200_0, 50), &z_50_0);
    (z11, z_250_0)
}

// z^(p - 2) = z^(2^255 - 21), the inverse of z for z not zero mod p.
pub(crate) fn fe_invert(z: &Fe) -> Fe {
    let (z11, z_250_0) = fe_pow_2_250(z);
    fe_mul(&fe_sq_n(&z_250_0, 5), &z11)
}

// z^((p - 5) / 8) = z^(2^252 - 3), the power the square root in the point
// decoder takes.
pub(crate) fn fe_pow2523(z: &Fe) -> Fe {
    let (_, z_250_0) = fe_pow_2_250(z);
    fe_mul(&fe_sq_n(&z_250_0, 2), z)
}
