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

//! Scalar checks and modular addition for BIP32 private derivation.

/// The secp256k1 group order n, big-endian.
pub const ORDER: [u8; 32] = [
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFE,
    0xBA, 0xAE, 0xDC, 0xE6, 0xAF, 0x48, 0xA0, 0x3B, 0xBF, 0xD2, 0x5E, 0x8C, 0xD0, 0x36, 0x41, 0x41,
];

fn to_limbs(bytes: &[u8; 32]) -> [u64; 4] {
    let mut limbs = [0u64; 4];
    for (i, limb) in limbs.iter_mut().enumerate() {
        let mut chunk = [0u8; 8];
        chunk.copy_from_slice(&bytes[i * 8..(i + 1) * 8]);
        *limb = u64::from_be_bytes(chunk);
    }
    limbs
}

/// a - b over four big-endian limbs, and the borrow out: 1 when a < b. No
/// branch on either value.
fn sub(a: &[u64; 4], b: &[u64; 4]) -> ([u64; 4], u64) {
    let mut out = [0u64; 4];
    let mut borrow = 0u64;
    for i in (0..4).rev() {
        let (d1, b1) = a[i].overflowing_sub(b[i]);
        let (d2, b2) = d1.overflowing_sub(borrow);
        out[i] = d2;
        borrow = u64::from(b1 | b2);
    }
    (out, borrow)
}

/// True when `s` is a valid secp256k1 scalar for a private key or tweak:
/// nonzero and strictly below the group order. Every limb is read whatever
/// the value: the borrow of `s - n` says below, an OR of the limbs nonzero.
pub fn is_valid_scalar(s: &[u8; 32]) -> bool {
    let v = to_limbs(s);
    let (_, below) = sub(&v, &to_limbs(&ORDER));
    let any = v.iter().fold(0u64, |a, &x| a | x);
    let nonzero = (any | any.wrapping_neg()) >> 63;
    below & nonzero == 1
}

/// Add two valid BIP32 scalars modulo the group order. The sum is below
/// twice the order. Always compute one subtraction and select its result
/// when the sum carries or reaches the order.
pub fn add_mod_n(a: &[u8; 32], b: &[u8; 32]) -> [u8; 32] {
    let (av, bv) = (to_limbs(a), to_limbs(b));
    let mut sum = [0u64; 4];
    let mut carry = 0u64;
    for i in (0..4).rev() {
        let (s1, c1) = av[i].overflowing_add(bv[i]);
        let (s2, c2) = s1.overflowing_add(carry);
        sum[i] = s2;
        carry = u64::from(c1 | c2);
    }
    let (diff, borrow) = sub(&sum, &to_limbs(&ORDER));
    // black_box keeps the compiler from turning the mask back into a branch.
    let mask = core::hint::black_box(0u64.wrapping_sub(carry | (borrow ^ 1)));
    let mut out = [0u8; 32];
    for i in 0..4 {
        let limb = (diff[i] & mask) | (sum[i] & !mask);
        out[i * 8..(i + 1) * 8].copy_from_slice(&limb.to_be_bytes());
    }
    out
}
