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

//! `Fp4` is a field and its arithmetic is the one `fp4.rs` documents: the
//! non-residue that makes `Y^2 - u` irreducible, `Y^2 = u`, and the field laws
//! and inverse on many pseudo-random elements.

use super::element::{Fp, P};
use super::ext::Fp2;
use super::fp4::Fp4;
use alloc::vec;
use alloc::vec::Vec;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn fp(&mut self) -> Fp {
        Fp::from_u64(self.next() % P)
    }
    fn fp4(&mut self) -> Fp4 {
        Fp4::new(Fp2::new(self.fp(), self.fp()), Fp2::new(self.fp(), self.fp()))
    }
}

#[test]
fn minus_seven_is_a_non_residue() {
    // The criterion of Euler: (-7)^((p-1)/2) = -1, so u (norm -7) is no square in Fp2.
    let minus_seven = Fp::ZERO - Fp::from_u64(7);
    assert_eq!(minus_seven.pow((P - 1) / 2), Fp::ZERO - Fp::ONE);
}

#[test]
fn y_squared_is_u() {
    let y = Fp4::new(Fp2::ZERO, Fp2::ONE);
    assert_eq!(y * y, Fp4::from_fp2(Fp2::new(Fp::ZERO, Fp::ONE)));
}

#[test]
fn field_laws_and_inverse() {
    let mut r = Rng(0x9e37_79b9_7f4a_7c15);
    for _ in 0..2000 {
        let (a, b, c) = (r.fp4(), r.fp4(), r.fp4());
        assert_eq!(a * b, b * a);
        assert_eq!((a * b) * c, a * (b * c));
        assert_eq!(a * (b + c), a * b + a * c);
        assert_eq!(a + (-a), Fp4::ZERO);
        assert_eq!(a * Fp4::ONE, a);
        if a != Fp4::ZERO {
            assert_eq!(a * a.inv(), Fp4::ONE);
        }
        assert_eq!(a.pow(5), a * a * a * a * a);
    }
    assert_eq!(Fp4::ZERO.inv(), Fp4::ZERO);
}

#[test]
fn base_field_embeds() {
    let mut r = Rng(7);
    for _ in 0..200 {
        let (x, y) = (r.fp(), r.fp());
        assert_eq!(Fp4::from_base(x) * Fp4::from_base(y), Fp4::from_base(x * y));
        assert_eq!(Fp4::from_base(x).coords(), [x, Fp::ZERO, Fp::ZERO, Fp::ZERO]);
    }
}

/// The elements most likely to expose a reduction slip: 0, 1, u, Y, and each
/// limb set to p - 1.
fn edges() -> Vec<Fp4> {
    let max = Fp::from_u64(P - 1);
    let mut v = vec![
        Fp4::ZERO,
        Fp4::ONE,
        Fp4::from_fp2(Fp2::new(Fp::ZERO, Fp::ONE)),
        Fp4::new(Fp2::ZERO, Fp2::ONE),
        Fp4::new(Fp2::new(max, max), Fp2::new(max, max)),
    ];
    for i in 0..4 {
        let mut c = [Fp::ZERO; 4];
        c[i] = max;
        v.push(Fp4::new(Fp2::new(c[0], c[1]), Fp2::new(c[2], c[3])));
    }
    v
}

#[test]
fn field_laws_on_edge_elements() {
    let es = edges();
    for &a in &es {
        for &b in &es {
            assert_eq!(a * b, b * a);
            assert_eq!(a + b - b, a);
            for &c in &es {
                assert_eq!((a * b) * c, a * (b * c));
                assert_eq!(a * (b + c), a * b + a * c);
            }
        }
        if a != Fp4::ZERO {
            assert_eq!(a * a.inv(), Fp4::ONE);
        }
    }
}

#[test]
fn y_to_the_fourth_is_seven() {
    // Y^2 = u and u^2 = 7, so Y^4 = 7 in the base field.
    let y = Fp4::new(Fp2::ZERO, Fp2::ONE);
    assert_eq!(y.pow(4), Fp4::from_base(Fp::from_u64(7)));
    assert_eq!(y.pow(8), Fp4::from_base(Fp::from_u64(49)));
}
