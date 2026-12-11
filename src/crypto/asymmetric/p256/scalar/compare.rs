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

//! P-256 scalar predicates in constant time: `is_valid` (below n),
//! `ct_is_high`, zero tests, `ct_select`, `ct_eq` and `negate`.

use super::types::Scalar;

#[inline]
fn ct_lt_u64(a: u64, b: u64) -> u64 {
    let x = a ^ ((a ^ b) | (a.wrapping_sub(b) ^ b));
    x >> 63
}

pub(crate) fn is_valid(s: &Scalar) -> bool {
    let mut lt: u64 = 0;
    let mut eq: u64 = 1;

    for i in (0..4).rev() {
        let a = s.0[i];
        let n = Scalar::N[i];
        let a_lt_n = ct_lt_u64(a, n);
        let a_gt_n = ct_lt_u64(n, a);
        lt |= eq & a_lt_n;
        eq &= (1 - a_lt_n) & (1 - a_gt_n);
    }

    lt == 1
}

/// (n - 1) / 2, little-endian limbs: a scalar above it is high, and ECDSA
/// low-s form takes n - s in its place (NKA-2026-141).
const HALF_N: [u64; 4] =
    [0x79DC_E561_7E31_92A8, 0xDE73_7D56_D38B_CF42, 0x7FFF_FFFF_FFFF_FFFF, 0x7FFF_FFFF_8000_0000];

impl Scalar {
    /// 1 when the scalar is above (n - 1) / 2, else 0, with no branch on it.
    /// The high bit alone said 0 for the values in (n - 1) / 2 + 1 to 2^255 - 1.
    pub fn ct_is_high(&self) -> u64 {
        let (mut gt, mut eq) = (0u64, 1u64);
        for i in (0..4).rev() {
            let (a, h) = (self.0[i], HALF_N[i]);
            let a_gt_h = ct_lt_u64(h, a);
            let a_lt_h = ct_lt_u64(a, h);
            gt |= eq & a_gt_h;
            eq &= (1 - a_gt_h) & (1 - a_lt_h);
        }
        gt
    }

    pub fn is_zero(&self) -> bool {
        self.0 == [0, 0, 0, 0]
    }

    pub fn ct_is_zero(&self) -> u64 {
        let or = self.0[0] | self.0[1] | self.0[2] | self.0[3];
        let is_nonzero = (or | or.wrapping_neg()) >> 63;
        1 ^ is_nonzero
    }

    pub fn ct_select(mask: u64, a: &Self, b: &Self) -> Self {
        Self([
            (a.0[0] & mask) | (b.0[0] & !mask),
            (a.0[1] & mask) | (b.0[1] & !mask),
            (a.0[2] & mask) | (b.0[2] & !mask),
            (a.0[3] & mask) | (b.0[3] & !mask),
        ])
    }

    pub fn ct_eq(&self, other: &Self) -> bool {
        let mut diff = 0u64;
        diff |= self.0[0] ^ other.0[0];
        diff |= self.0[1] ^ other.0[1];
        diff |= self.0[2] ^ other.0[2];
        diff |= self.0[3] ^ other.0[3];
        diff == 0
    }

    pub fn negate(&self) -> Self {
        let mut result = [0u64; 4];
        let mut borrow = 0i128;

        for (out, (a, b)) in result.iter_mut().zip(Self::N.iter().zip(self.0.iter())) {
            borrow += *a as i128 - *b as i128;

            if borrow < 0 {
                *out = (borrow + (1i128 << 64)) as u64;

                borrow = -1;
            } else {
                *out = borrow as u64;

                borrow = 0;
            }
        }

        Self(result)
    }
}
