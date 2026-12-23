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

//! The DEEP quotient, the one codeword FRI tests:
//!
//! `D(x) = sum over k of (sum_c g_kc T_c(x) - a_k) / (x - z g^k)
//!       + (sum_i h_i C_i(x) - b) / (x - z)`,
//!
//! with `a_k = sum_c g_kc T_c(z g^k)` and `b = sum_i h_i C_i(z)` the claimed
//! values folded once. Its degree is below `t` exactly when every claim is the
//! committed column's value there. Prover and verifier evaluate it with the
//! same function, the prover with its inverses batched over a coset.

use super::geometry::Geometry;
use super::{from_coords, scale, trace};
use crate::field::{Fp, Fp4};
use alloc::vec::Vec;

/// The claims `a_k` for each row of the window, then `b`.
pub fn claims(geo: &Geometry, gammas: &[Fp4], frame: &[Fp4], comp_ood: &[Fp4]) -> Vec<Fp4> {
    let (w, ww) = (geo.width, geo.width * geo.window);
    let mut out: Vec<Fp4> = (0..geo.window)
        .map(|k| (0..w).fold(Fp4::ZERO, |a, c| a + gammas[k * w + c] * frame[k * w + c]))
        .collect();
    out.push(comp_ood.iter().zip(&gammas[ww..]).fold(Fp4::ZERO, |a, (v, h)| a + *h * *v));
    out
}

/// `D(x)` from the trace row and composition row at `x` and `invs[k] = 1/(x - z g^k)`.
pub fn value(
    geo: &Geometry,
    row: &[Fp],
    comp: &[Fp],
    invs: &[Fp4],
    gammas: &[Fp4],
    claims: &[Fp4],
) -> Fp4 {
    let (w, ww) = (geo.width, geo.width * geo.window);
    let mut acc = Fp4::ZERO;
    for k in 0..geo.window {
        let f = (0..w).fold(Fp4::ZERO, |a, c| a + scale(gammas[k * w + c], row[c]));
        acc = acc + (f - claims[k]) * invs[k];
    }
    let h = comp.chunks(4).zip(&gammas[ww..]).fold(Fp4::ZERO, |a, (c, h)| a + *h * from_coords(c));
    acc + (h - claims[geo.window]) * invs[0]
}

/// `D` over the whole commitment domain, one coset at a time, in position order.
pub fn codeword(
    geo: &Geometry,
    trace_polys: &[Vec<Fp>],
    comp_polys: &[Vec<Fp>],
    z: Fp4,
    gammas: &[Fp4],
    claims: &[Fp4],
) -> Vec<Fp4> {
    let zk: Vec<Fp4> = (0..geo.window).map(|k| z * Fp4::from_base(geo.g.pow(k as u64))).collect();
    let mut out = alloc::vec![Fp4::ZERO; geo.n];
    for c in 0..geo.blowup {
        let tr = trace::extend(trace_polys, geo, c);
        let cp = trace::extend(comp_polys, geo, c);
        let s = geo.coset_shift(c);
        let xs: Vec<Fp> =
            (0..geo.t).scan(s, |x, _| Some(core::mem::replace(x, *x * geo.g))).collect();
        let dens: Vec<Fp4> =
            xs.iter().flat_map(|x| zk.iter().map(move |p| Fp4::from_base(*x) - *p)).collect();
        let invs = super::inv_all(&dens);
        let vals = crate::par::map_index(geo.t, |i| {
            let row: Vec<Fp> = tr.iter().map(|col| col[i]).collect();
            let comp: Vec<Fp> = cp.iter().map(|col| col[i]).collect();
            value(geo, &row, &comp, &invs[i * geo.window..(i + 1) * geo.window], gammas, claims)
        });
        for (i, v) in vals.into_iter().enumerate() {
            out[c + geo.blowup * i] = v;
        }
    }
    out
}
