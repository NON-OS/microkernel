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

//! The composition polynomial: the transition constraints over the vanishing
//! polynomial of the trace subgroup, the last `window - 1` rows exempt, and
//! each boundary constraint over its row, batched by coefficients from `Fp4`.
//! The prover evaluates it on the coset `shift * <omega_(split t)>`, enough
//! points for its degree, and cuts it into `split` columns of `t` coefficients:
//! `C(x) = sum of x^(i t) C_i(x)`. The verifier evaluates it once, at `z`.

use super::geometry::Geometry;
use super::{scale, NoxAir};
use crate::field::{Fp, Fp4};
use crate::fri::root_of_unity;
use crate::poly::{intt, lde_from_coeffs};
use alloc::vec::Vec;

/// The number of batching coefficients: one per transition and per boundary.
pub fn num_coeffs<A: NoxAir>(air: &A) -> usize {
    air.num_transition() + air.boundary().len()
}

/// The composition columns, each as four coordinate polynomials of `t`
/// coefficients, column by column: the order of a composition row.
pub fn columns<A: NoxAir>(
    air: &A,
    geo: &Geometry,
    trace: &[Vec<Fp>],
    periodic: &[Vec<Fp>],
    coeffs: &[Fp4],
) -> Vec<Vec<Fp>> {
    let (t, st) = (geo.t, geo.split * geo.t);
    let omega_st = root_of_unity(geo.log_t + geo.split.trailing_zeros());
    let exempt_at: Vec<Fp> = (1..geo.window).map(|k| geo.g.pow((t - k) as u64)).collect();
    let bounds = air.boundary();
    let rows: Vec<Fp> = bounds.iter().map(|b| geo.g.pow(b.1 as u64)).collect();
    let (tc, bc) = coeffs.split_at(air.num_transition());
    let mut values = alloc::vec![Fp4::ZERO; st];
    for c in 0..geo.split {
        let s = geo.shift * omega_st.pow(c as u64);
        let cols = crate::par::map_slice(trace, |cf| lde_from_coeffs(cf, s, geo.g, t));
        let per = crate::par::map_slice(periodic, |cf| lde_from_coeffs(cf, s, geo.g, t));
        let zh_inv = (s.pow(t as u64) - Fp::ONE).inv();
        let xs: Vec<Fp> = (0..t).scan(s, |x, _| Some(core::mem::replace(x, *x * geo.g))).collect();
        let dens: Vec<Fp> = xs.iter().flat_map(|x| rows.iter().map(move |r| *x - *r)).collect();
        let invs = super::inv_all(&dens);
        let out = crate::par::map_index(t, |i| {
            let x = xs[i];
            let window: Vec<Fp> = (0..geo.window)
                .flat_map(|k| cols.iter().map(move |col| col[(i + k) % t]))
                .collect();
            let p: Vec<Fp> = per.iter().map(|col| col[i]).collect();
            let factor = exempt_at.iter().fold(zh_inv, |e, at| e * (x - *at));
            let tr = air.transition_fp(&window, &p);
            let mut acc =
                tr.iter().zip(tc).fold(Fp4::ZERO, |a, (v, cf)| a + scale(*cf, *v * factor));
            for (j, ((col, _, expected), cf)) in bounds.iter().zip(bc).enumerate() {
                acc = acc + scale(*cf, (window[*col] - *expected) * invs[i * rows.len() + j]);
            }
            acc
        });
        for (i, v) in out.into_iter().enumerate() {
            values[c + geo.split * i] = v;
        }
    }
    let shift_inv = geo.shift.inv();
    let mut polys = Vec::with_capacity(4 * geo.split);
    let coords: Vec<Vec<Fp>> = (0..4)
        .map(|k| {
            let mut cf = intt(&values.iter().map(|v| v.coords()[k]).collect::<Vec<Fp>>(), omega_st);
            let mut sk = Fp::ONE;
            for a in cf.iter_mut() {
                *a = *a * sk;
                sk = sk * shift_inv;
            }
            cf
        })
        .collect();
    for i in 0..geo.split {
        for k in &coords {
            polys.push(k[i * t..(i + 1) * t].to_vec());
        }
    }
    polys
}

/// The composition at `z` from the claimed frame, with this side's own algebra.
pub fn at_z<A: NoxAir>(
    air: &A,
    geo: &Geometry,
    z: Fp4,
    frame: &[Fp4],
    periodic: &[Fp4],
    coeffs: &[Fp4],
) -> Fp4 {
    let t = geo.t as u64;
    let zh_inv = (z.pow(t) - Fp4::ONE).inv();
    let exempt =
        (1..geo.window).fold(Fp4::ONE, |e, k| e * (z - Fp4::from_base(geo.g.pow(t - k as u64))));
    let tr = air.transition_fp4(frame, periodic);
    let (tc, bc) = coeffs.split_at(air.num_transition());
    let mut acc = tr.iter().zip(tc).fold(Fp4::ZERO, |a, (v, cf)| a + *cf * (*v * exempt * zh_inv));
    for ((col, row, expected), cf) in air.boundary().iter().zip(bc) {
        let den = z - Fp4::from_base(geo.g.pow(*row as u64));
        acc = acc + *cf * ((frame[*col] - Fp4::from_base(*expected)) * den.inv());
    }
    acc
}
