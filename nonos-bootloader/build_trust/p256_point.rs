// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

// Whether 64 bytes are a point of the curve P-256: x and y below the prime p
// and y^2 = x^3 - 3x + b (mod p). Run once by the build, over a public key, so
// it is written to be read and not to be fast or constant in time. Included by
// the build script, hence no inner doc.

type Num = [u64; 4];

const P: Num = [0xFFFF_FFFF_FFFF_FFFF, 0x0000_0000_FFFF_FFFF, 0, 0xFFFF_FFFF_0000_0001];
const B: Num =
    [0x3BCE_3C3E_27D2_604B, 0x651D_06B0_CC53_B0F6, 0xB3EB_BD55_7698_86BC, 0x5AC6_35D8_AA3A_93E7];

fn from_be(bytes: &[u8]) -> Num {
    let mut n = [0; 4];
    for (i, b) in bytes.iter().rev().enumerate() {
        n[i / 8] |= u64::from(*b) << (8 * (i % 8));
    }
    n
}

fn below(a: &Num, b: &Num) -> bool {
    a.iter().rev().lt(b.iter().rev())
}

/// `a - b`, wrapping at 2^256.
fn minus(a: &Num, b: &Num) -> Num {
    let (mut out, mut borrow) = ([0; 4], false);
    for i in 0..4 {
        let (d, one) = a[i].overflowing_sub(b[i]);
        let (d, two) = d.overflowing_sub(u64::from(borrow));
        (out[i], borrow) = (d, one || two);
    }
    out
}

/// `a + b` for two numbers below p.
fn add(a: &Num, b: &Num) -> Num {
    let (mut out, mut carry) = ([0; 4], false);
    for i in 0..4 {
        let (s, one) = a[i].overflowing_add(b[i]);
        let (s, two) = s.overflowing_add(u64::from(carry));
        (out[i], carry) = (s, one || two);
    }
    if carry || !below(&out, &P) {
        minus(&out, &P)
    } else {
        out
    }
}

fn mul(a: &Num, b: &Num) -> Num {
    let mut out = [0; 4];
    for bit in (0..256).rev() {
        out = add(&out, &out);
        if b[bit / 64] >> (bit % 64) & 1 == 1 {
            out = add(&out, a);
        }
    }
    out
}

/// `xy`: x then y, 32 bytes each, big-endian.
fn on_p256(xy: &[u8]) -> bool {
    let (x, y) = (from_be(&xy[..32]), from_be(&xy[32..]));
    if !below(&x, &P) || !below(&y, &P) {
        return false;
    }
    let three_x = add(&add(&x, &x), &x);
    let right = add(&add(&mul(&mul(&x, &x), &x), &minus(&P, &three_x)), &B);
    mul(&y, &y) == right
}
