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

//! The product reduced by the special form of P is the canonical value a
//! `u128` modulo gives, for every pair of words at the edges of the field
//! and of its halves, and over a large sample, so a proof made with one is
//! the proof made with the other.

use crate::crypto::stark::field::{Fp, P};

const EPS: u64 = 0xFFFF_FFFF;

fn by_modulo(a: u64, b: u64) -> u64 {
    ((a as u128 * b as u128) % P as u128) as u64
}

fn edges() -> Vec<u64> {
    let mut v = vec![0, 1, 2, 3, EPS - 1, EPS, EPS + 1, 1 << 32, 1 << 63, P - 1, P - 2, P - EPS];
    for k in [31u32, 33, 47, 48, 62] {
        v.extend([(1u64 << k) - 1, 1u64 << k, (1u64 << k) + 1]);
    }
    v.extend([P / 2, P / 2 + 1, P - (1 << 32), 0xFFFF_FFFF_0000_0000, 0x8000_0000_8000_0000]);
    v.retain(|&x| x < P);
    v
}

#[test]
fn every_edge_pair_reduces_as_the_modulo_does() {
    let e = edges();
    for &a in &e {
        for &b in &e {
            let got = (Fp::from_u64(a) * Fp::from_u64(b)).value();
            assert_eq!(got, by_modulo(a, b), "{a:#x} * {b:#x}");
            assert!(got < P, "{a:#x} * {b:#x} not canonical");
        }
    }
}

#[test]
fn a_large_sample_reduces_as_the_modulo_does() {
    let mut s = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        s
    };
    for i in 0..2_000_000u32 {
        // Every fourth draw is pushed near P or near a power of two, where a
        // carry or a missed subtraction would show.
        let (mut a, mut b) = (next() % P, next() % P);
        if i % 4 == 0 {
            a = P - 1 - (a & 0xFFFF);
            b = P - 1 - (b & 0xFFFF_FFFF);
        }
        assert_eq!((Fp::from_u64(a) * Fp::from_u64(b)).value(), by_modulo(a, b), "{a:#x} * {b:#x}");
    }
}
