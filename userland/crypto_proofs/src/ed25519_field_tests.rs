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

//! fe_tobytes gives the canonical bytes of every field value: the value
//! fe_frombytes read, reduced mod p, against big-integer reduction, from
//! p minus 40 to p plus 40, for every 2^255 - k with k in 1 to 40, and for
//! 100,000 random values (NKA-2026-171).

use crate::crypto::asymmetric::ed25519::{fe_frombytes, fe_tobytes};

/// p = 2^255 - 19, little-endian.
const P: [u8; 32] = {
    let mut p = [0xffu8; 32];
    p[0] = 0xed;
    p[31] = 0x7f;
    p
};

/// a - b over 32 little-endian bytes, wrapping at 2^256.
fn sub(a: &[u8; 32], b: &[u8; 32]) -> [u8; 32] {
    let (mut out, mut borrow) = ([0u8; 32], 0i16);
    for i in 0..32 {
        let d = i16::from(a[i]) - i16::from(b[i]) - borrow;
        borrow = i16::from(d < 0);
        out[i] = d.rem_euclid(256) as u8;
    }
    out
}

/// a + k, wrapping at 2^256.
fn add(a: &[u8; 32], k: u8) -> [u8; 32] {
    let (mut out, mut carry) = (*a, u16::from(k));
    for b in out.iter_mut() {
        let s = u16::from(*b) + carry;
        *b = s as u8;
        carry = s >> 8;
    }
    out
}

/// The canonical bytes of the value the decoder reads: the low 255 bits,
/// less p once when at or above it (the value is below 2^255 < 2p).
fn reduced(v: &[u8; 32]) -> [u8; 32] {
    let mut low = *v;
    low[31] &= 0x7f;
    let at_least_p = low.iter().rev().zip(P.iter().rev()).find(|(a, b)| a != b);
    match at_least_p {
        Some((a, b)) if a < b => low,
        _ => sub(&low, &P),
    }
}

fn round_trip(v: &[u8; 32]) -> [u8; 32] {
    fe_tobytes(&fe_frombytes(v))
}

#[test]
fn values_around_p_and_below_2_255_come_back_reduced() {
    let mut forty = [0u8; 32];
    forty[0] = 40;
    let mut v = sub(&P, &forty);
    for _ in 0..=80 {
        assert_eq!(round_trip(&v), reduced(&v), "{v:02x?}");
        v = add(&v, 1);
    }
    let mut top = [0xffu8; 32];
    top[31] = 0x7f;
    for k in 0..40u8 {
        let v = sub(&top, &add(&[0; 32], k));
        assert_eq!(round_trip(&v), reduced(&v), "2^255 - {}", u32::from(k) + 1);
    }
}

#[test]
fn every_value_from_p_to_2_255_comes_back_as_itself_less_p() {
    for k in 0..19u8 {
        let v = add(&P, k);
        let mut want = [0u8; 32];
        want[0] = k;
        assert_eq!(round_trip(&v), want, "p + {k}");
    }
}

#[test]
fn random_values_come_back_reduced() {
    let mut x = 0x9e37_79b9_7f4a_7c15u64;
    for _ in 0..100_000 {
        let mut v = [0u8; 32];
        for chunk in v.chunks_mut(8) {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            chunk.copy_from_slice(&x.to_le_bytes());
        }
        assert_eq!(round_trip(&v), reduced(&v), "{v:02x?}");
    }
}
