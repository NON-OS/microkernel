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

//! Ed25519 point encoding: `ge_pack` normalizes by Z and stores y with
//! the sign of x in the top bit; `ge_unpack` recovers x by square root
//! and rejects encodings that are not on the curve or not canonical: y at
//! or above p, or x zero with its sign bit set (RFC 8032 5.1.3).

use super::ops::ge_identity;
use super::types::{GeP3, D};
use crate::crypto::asymmetric::ed25519::field::{
    fe_add, fe_equal, fe_frombytes, fe_invert, fe_is_odd, fe_mul, fe_pow2523, fe_sq, fe_sub,
    fe_tobytes, Fe,
};

pub(crate) fn ge_pack(p: &GeP3) -> [u8; 32] {
    let z_inv = fe_invert(&p.z);
    let x = fe_mul(&p.x, &z_inv);
    let y = fe_mul(&p.y, &z_inv);
    let mut s = fe_tobytes(&y);
    let sign = (fe_is_odd(&x) as u8) & 1;
    s[31] |= sign << 7;
    s
}

pub(crate) fn ge_unpack(s: &[u8; 32]) -> Option<GeP3> {
    // y as written must be below p: fe_frombytes takes the 255 bits mod p,
    // so an encoding of y + p would otherwise decode to the point of y.
    if !below_p(s) {
        return None;
    }
    let y = fe_frombytes(s);
    let y2 = fe_sq(&y);
    let u = fe_sub(&y2, &Fe::one());
    let v = fe_add(&fe_mul(&D, &y2), &Fe::one());

    let v2 = fe_sq(&v);
    let v3 = fe_mul(&v2, &v);
    let v4 = fe_sq(&v2);
    let v7 = fe_mul(&v3, &v4);
    let uv3 = fe_mul(&u, &v3);
    let uv7 = fe_mul(&u, &v7);
    let mut x = fe_mul(&uv3, &fe_pow2523(&uv7));

    let x2v = fe_mul(&fe_sq(&x), &v);

    if !fe_equal(&x2v, &u) {
        let sqrtm1 = Fe([
            -32595792, -7943725, 9377950, 3500415, 12389472, -272473, -25146209, -2005654, 326686,
            11406482,
        ]);
        x = fe_mul(&x, &sqrtm1);
        let x2v = fe_mul(&fe_sq(&x), &v);
        if !fe_equal(&x2v, &u) {
            return None;
        }
    }

    let sign = (s[31] >> 7) & 1;
    // x = 0 has one encoding, sign 0; with the sign bit set it is refused.
    if sign == 1 && fe_equal(&x, &Fe::zero()) {
        return None;
    }
    if (fe_is_odd(&x) as u8) != sign {
        x = fe_sub(&Fe::zero(), &x);
    }

    Some(GeP3 { x, y, z: Fe::one(), t: fe_mul(&x, &y) })
}

/// Whether the 255-bit y of an encoding is below p = 2^255 - 19, read from
/// the bytes alone: p is 0xed, thirty 0xff and 0x7f, little-endian.
fn below_p(s: &[u8; 32]) -> bool {
    !(s[31] & 0x7f == 0x7f && s[1..31].iter().all(|b| *b == 0xff) && s[0] >= 0xed)
}

pub(crate) fn ge_basepoint() -> GeP3 {
    let enc: [u8; 32] = [
        0x58, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66,
        0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66,
        0x66, 0x66,
    ];
    ge_unpack(&enc).unwrap_or_else(ge_identity)
}
