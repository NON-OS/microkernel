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

//! One FRI fold over `Fp4` challenges: `L'[i] = (a + b)/2 + beta * (a - b)/(2x)`
//! with `a = L[i]`, `b = L[i + half]`, `x = shift * omega^i`, the same algebra
//! as `fri::fold_ext` with the challenge drawn from `Fp4`.

use crate::field::{Fp, Fp4};
use alloc::vec::Vec;

/// `a * s` for a base-field scalar `s`.
#[inline]
pub fn scale(a: Fp4, s: Fp) -> Fp4 {
    Fp4::new(a.c0.mul_base(s), a.c1.mul_base(s))
}

/// The folded value of one pair at the point `x`.
#[inline]
pub fn fold_pair(a: Fp4, b: Fp4, beta: Fp4, x: Fp, inv2: Fp) -> Fp4 {
    scale(a + b, inv2) + beta * scale(a - b, inv2 * x.inv())
}

/// Fold a whole layer over the coset `shift * <omega>`.
pub fn fold_layer(evals: &[Fp4], beta: Fp4, shift: Fp, omega: Fp, inv2: Fp) -> Vec<Fp4> {
    let half = evals.len() / 2;
    let mut out = Vec::with_capacity(half);
    let mut x = shift;
    for i in 0..half {
        out.push(fold_pair(evals[i], evals[i + half], beta, x, inv2));
        x = x * omega;
    }
    out
}
