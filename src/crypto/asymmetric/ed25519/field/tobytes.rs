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

//! The canonical 32 bytes of a field element: the value reduced mod p
//! from limbs as they stand, signed (ref10, NKA-2026-171).

use super::types::Fe;

pub(crate) fn fe_tobytes(f: &Fe) -> [u8; 32] {
    let mut h0 = f.0[0] as i64;
    let mut h1 = f.0[1] as i64;
    let mut h2 = f.0[2] as i64;
    let mut h3 = f.0[3] as i64;
    let mut h4 = f.0[4] as i64;
    let mut h5 = f.0[5] as i64;
    let mut h6 = f.0[6] as i64;
    let mut h7 = f.0[7] as i64;
    let mut h8 = f.0[8] as i64;
    let mut h9 = f.0[9] as i64;

    // ref10: q is the floor of the value over p, read from the limbs as
    // they stand, signed; a balanced carry pass first would leave limbs
    // negative under a chain that assumes they are not (NKA-2026-171).
    let mut q: i64 = (19 * h9 + (1 << 24)) >> 25;
    q = (h0 + q) >> 26;
    q = (h1 + q) >> 25;
    q = (h2 + q) >> 26;
    q = (h3 + q) >> 25;
    q = (h4 + q) >> 26;
    q = (h5 + q) >> 25;
    q = (h6 + q) >> 26;
    q = (h7 + q) >> 25;
    q = (h8 + q) >> 26;
    q = (h9 + q) >> 25;

    h0 += q * 19;

    let c = h0 >> 26;
    h1 += c;
    h0 -= c << 26;
    let c = h1 >> 25;
    h2 += c;
    h1 -= c << 25;
    let c = h2 >> 26;
    h3 += c;
    h2 -= c << 26;
    let c = h3 >> 25;
    h4 += c;
    h3 -= c << 25;
    let c = h4 >> 26;
    h5 += c;
    h4 -= c << 26;
    let c = h5 >> 25;
    h6 += c;
    h5 -= c << 25;
    let c = h6 >> 26;
    h7 += c;
    h6 -= c << 26;
    let c = h7 >> 25;
    h8 += c;
    h7 -= c << 25;
    let c = h8 >> 26;
    h9 += c;
    h8 -= c << 26;
    h9 &= (1 << 25) - 1;

    [
        h0 as u8,
        (h0 >> 8) as u8,
        (h0 >> 16) as u8,
        ((h0 >> 24) | (h1 << 2)) as u8,
        (h1 >> 6) as u8,
        (h1 >> 14) as u8,
        ((h1 >> 22) | (h2 << 3)) as u8,
        (h2 >> 5) as u8,
        (h2 >> 13) as u8,
        ((h2 >> 21) | (h3 << 5)) as u8,
        (h3 >> 3) as u8,
        (h3 >> 11) as u8,
        ((h3 >> 19) | (h4 << 6)) as u8,
        (h4 >> 2) as u8,
        (h4 >> 10) as u8,
        (h4 >> 18) as u8,
        h5 as u8,
        (h5 >> 8) as u8,
        (h5 >> 16) as u8,
        ((h5 >> 24) | (h6 << 1)) as u8,
        (h6 >> 7) as u8,
        (h6 >> 15) as u8,
        ((h6 >> 23) | (h7 << 3)) as u8,
        (h7 >> 5) as u8,
        (h7 >> 13) as u8,
        ((h7 >> 21) | (h8 << 4)) as u8,
        (h8 >> 4) as u8,
        (h8 >> 12) as u8,
        ((h8 >> 20) | (h9 << 6)) as u8,
        (h9 >> 2) as u8,
        (h9 >> 10) as u8,
        (h9 >> 18) as u8,
    ]
}
