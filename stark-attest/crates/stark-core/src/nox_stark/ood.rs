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

//! The out-of-domain side: the point `z`, the columns there, and the periodic
//! columns there. `z` is drawn from `Fp4` outside the base field, so it lies
//! on no domain either side evaluates over and every quotient at it exists.

use super::from_coords;
use super::geometry::Geometry;
use crate::field::{Fp, Fp4};
use crate::nox_transcript::NoxTranscript;
use crate::poly::batch_inv;
use alloc::vec::Vec;

/// Draw `z`, again while it falls in the base field (about `2^-192` a draw).
pub fn draw_point(t: &mut NoxTranscript) -> Fp4 {
    loop {
        let z = t.challenge_fp4();
        if z.c1 != crate::field::Fp2::ZERO || z.c0.c1 != Fp::ZERO {
            return z;
        }
    }
}

/// A polynomial with base coefficients at a point of `Fp4`.
pub fn horner(coeffs: &[Fp], x: Fp4) -> Fp4 {
    coeffs.iter().rev().fold(Fp4::ZERO, |acc, c| acc * x + Fp4::from_base(*c))
}

/// Every trace column at `z * g^k`, row by row of the window.
pub fn frame(trace: &[Vec<Fp>], geo: &Geometry, z: Fp4) -> Vec<Fp4> {
    let mut out = Vec::with_capacity(geo.window * geo.width);
    for k in 0..geo.window {
        let at = z * Fp4::from_base(geo.g.pow(k as u64));
        out.extend(crate::par::map_slice(trace, |cf| horner(cf, at)));
    }
    out
}

/// Each composition column at `z`, from its four coordinate polynomials.
pub fn columns_at(comp: &[Vec<Fp>], z: Fp4) -> Vec<Fp4> {
    let units: Vec<Fp4> = (0..4)
        .map(|k| from_coords(&core::array::from_fn::<Fp, 4, _>(|i| Fp::from_u64((i == k) as u64))))
        .collect();
    comp.chunks(4)
        .map(|c| c.iter().zip(&units).fold(Fp4::ZERO, |acc, (cf, u)| acc + *u * horner(cf, z)))
        .collect()
}

/// The composition at `z` from its columns: the sum of `z^(i t) C_i(z)`.
pub fn recombine(geo: &Geometry, z: Fp4, cols: &[Fp4]) -> Fp4 {
    let zt = z.pow(geo.t as u64);
    cols.iter().rev().fold(Fp4::ZERO, |acc, c| acc * zt + *c)
}

/// Each periodic column (one value per trace row) interpolated at `z`, by the
/// closed-form Lagrange weights of the trace subgroup and one batch inversion.
pub fn periodic_at(geo: &Geometry, cols: &[Vec<Fp>], z: Fp4) -> Vec<Fp4> {
    if cols.is_empty() {
        return Vec::new();
    }
    let mut gi = Fp::ONE;
    let mut dens = Vec::with_capacity(geo.t);
    for _ in 0..geo.t {
        dens.push(z - Fp4::from_base(gi));
        gi = gi * geo.g;
    }
    let invs = batch_inv(&dens);
    let scale = (z.pow(geo.t as u64) - Fp4::ONE) * Fp4::from_base(Fp::from_u64(geo.t as u64).inv());
    let mut gi = Fp::ONE;
    let mut weights = Vec::with_capacity(geo.t);
    for iv in &invs {
        weights.push(scale * super::scale(*iv, gi));
        gi = gi * geo.g;
    }
    cols.iter()
        .map(|col| col.iter().zip(&weights).fold(Fp4::ZERO, |a, (y, w)| a + super::scale(*w, *y)))
        .collect()
}
