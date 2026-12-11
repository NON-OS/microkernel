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

//! The degree-4 extension `Fp4 = Fp2[Y]/(Y^2 - u)`, where `u` is the
//! generator of `Fp2 = Fp[X]/(X^2 - 7)` (so `u^2 = 7`). It is the challenge
//! field of the NOX proof profile: drawing fold and DEEP challenges from a
//! field of about 2^256 elements lowers the commit-phase error of the
//! proximity-gap bound far enough for the Johnson regime to give more than
//! 100 provable bits (docs/security/stark-transcripts.md). The kernel
//! attestation profile keeps `Fp2` and does not use this type.
//!
//! `Y^2 - u` is irreducible over `Fp2` because `u` is not a square there: an
//! element of `Fp2` is a square exactly when its norm is a square in `Fp`, and
//! `N(u) = -7` is a non-residue modulo `p` (checked in `tests`).

use super::element::Fp;
use super::ext::Fp2;

/// An element `c0 + c1*Y` of `Fp2[Y]/(Y^2 - u)`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fp4 {
    pub c0: Fp2,
    pub c1: Fp2,
}

/// `u * a` for `a = a0 + a1*X`: `7*a1 + a0*X`, since `X^2 = 7`.
#[inline]
fn mul_by_u(a: Fp2) -> Fp2 {
    Fp2::new(a.c1 * Fp::from_u64(7), a.c0)
}

impl Fp4 {
    pub const ZERO: Fp4 = Fp4 { c0: Fp2::ZERO, c1: Fp2::ZERO };
    pub const ONE: Fp4 = Fp4 { c0: Fp2::ONE, c1: Fp2::ZERO };

    #[inline]
    pub const fn new(c0: Fp2, c1: Fp2) -> Fp4 {
        Fp4 { c0, c1 }
    }

    #[inline]
    pub const fn from_fp2(a: Fp2) -> Fp4 {
        Fp4 { c0: a, c1: Fp2::ZERO }
    }

    #[inline]
    pub const fn from_base(a: Fp) -> Fp4 {
        Fp4 { c0: Fp2::from_base(a), c1: Fp2::ZERO }
    }

    /// The four base coordinates `(c0.c0, c0.c1, c1.c0, c1.c1)`.
    pub fn coords(self) -> [Fp; 4] {
        [self.c0.c0, self.c0.c1, self.c1.c0, self.c1.c1]
    }

    /// `c0 - c1*Y`, the conjugate over `Fp2`.
    #[inline]
    pub fn conjugate(self) -> Fp4 {
        Fp4 { c0: self.c0, c1: -self.c1 }
    }

    /// The norm to `Fp2`: `c0^2 - u*c1^2`.
    #[inline]
    pub fn norm(self) -> Fp2 {
        self.c0.square() - mul_by_u(self.c1.square())
    }

    /// The inverse; zero maps to zero, as `Fp2::inv` does.
    pub fn inv(self) -> Fp4 {
        let n = self.norm().inv();
        Fp4 { c0: self.c0 * n, c1: -(self.c1 * n) }
    }

    pub fn pow(self, mut exp: u64) -> Fp4 {
        let (mut base, mut acc) = (self, Fp4::ONE);
        while exp != 0 {
            if exp & 1 == 1 {
                acc = acc * base;
            }
            base = base * base;
            exp >>= 1;
        }
        acc
    }
}

impl core::ops::Add for Fp4 {
    type Output = Fp4;
    #[inline]
    fn add(self, b: Fp4) -> Fp4 {
        Fp4 { c0: self.c0 + b.c0, c1: self.c1 + b.c1 }
    }
}

impl core::ops::Sub for Fp4 {
    type Output = Fp4;
    #[inline]
    fn sub(self, b: Fp4) -> Fp4 {
        Fp4 { c0: self.c0 - b.c0, c1: self.c1 - b.c1 }
    }
}

impl core::ops::Neg for Fp4 {
    type Output = Fp4;
    #[inline]
    fn neg(self) -> Fp4 {
        Fp4 { c0: -self.c0, c1: -self.c1 }
    }
}

impl core::ops::Mul for Fp4 {
    type Output = Fp4;
    /// `(a0 + a1*Y)(b0 + b1*Y) = a0*b0 + u*a1*b1 + (a0*b1 + a1*b0)*Y`.
    #[inline]
    fn mul(self, b: Fp4) -> Fp4 {
        Fp4 { c0: self.c0 * b.c0 + mul_by_u(self.c1 * b.c1), c1: self.c0 * b.c1 + self.c1 * b.c0 }
    }
}
