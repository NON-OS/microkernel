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

//! The composition polynomial over the evaluation domain, coset by coset. It is
//! `compose_ext` at every point, computed with what each coset shares: the
//! order-`t` subgroup makes `x^t` one value per coset, so `Z_H(x)^-1` is one
//! inversion per coset; the exempt points and boundary rows are powers of `g`
//! taken once; the boundary denominators of a block share one inversion; and an
//! AIR with a base-field transition (`AirExt::transition_base`) is evaluated in
//! the base field, its sum alone lifted by the coefficients. Field arithmetic is
//! exact, so every value, and so every proof byte, is the one `compose_ext` gives.

use super::super::super::field::{Fp, Fp2};
use super::super::spec::AirExt;
use super::batch_inv;
use super::coset::extend;
use super::setup::Domain;
use alloc::vec::Vec;

pub(in crate::air) const BLOCK: usize = 1024;

pub(in crate::air) fn over_domain<A: AirExt>(
    air: &A,
    d: &Domain,
    trace: &[Vec<Fp>],
    periodic: &[Vec<Fp>],
    coeffs: &[Fp2],
) -> Vec<Fp2> {
    let t = d.t as u64;
    let exempt_at: Vec<Fp> = (1..d.window).map(|k| d.g.pow(t - k as u64)).collect();
    let boundary = air.boundary();
    let rows: Vec<Fp> = boundary.iter().map(|(_, row, _)| d.g.pow(*row as u64)).collect();
    let (tr_coeffs, bd_coeffs) = coeffs.split_at(air.num_transition().min(coeffs.len()));
    let mut comp_d = alloc::vec![Fp2::ZERO; d.n];
    for c in 0..d.blowup {
        let cols = extend(trace, d, c);
        let per = extend(periodic, d, c);
        let shift_c = d.coset_shift(c);
        let zh_inv = (shift_c.pow(t) - Fp::ONE).inv();
        let blocks = d.t.div_ceil(BLOCK);
        let parts = crate::par::map_index(blocks, |b| {
            let (lo, hi) = (b * BLOCK, ((b + 1) * BLOCK).min(d.t));
            let mut xs: Vec<Fp> = Vec::with_capacity(hi - lo);
            let mut x = shift_c * d.sub.pow(lo as u64);
            for _ in lo..hi {
                xs.push(x);
                x = x * d.sub;
            }
            let dens: Vec<Fp> = xs.iter().flat_map(|&x| rows.iter().map(move |&r| x - r)).collect();
            let invs = batch_inv(&dens);
            let mut window: Vec<Fp> = Vec::with_capacity(d.window * d.width);
            let mut periodic_i: Vec<Fp> = Vec::with_capacity(per.len());
            let mut out: Vec<Fp2> = Vec::with_capacity(hi - lo);
            for (p, &x) in xs.iter().enumerate() {
                let i = lo + p;
                window.clear();
                for k in 0..d.window {
                    let row = (i + k) % d.t;
                    window.extend(cols.iter().map(|col| col[row]));
                }
                periodic_i.clear();
                periodic_i.extend(per.iter().map(|col| col[i]));
                let scale = exempt_at.iter().fold(zh_inv, |e, &at| e * (x - at));
                let mut acc = Fp2::ZERO;
                match air.transition_base(&window, &periodic_i) {
                    Some(values) => {
                        for (v, cf) in values.iter().zip(tr_coeffs) {
                            acc = acc + cf.mul_base(*v * scale);
                        }
                    }
                    None => {
                        let w: Vec<Fp2> = window.iter().map(|v| Fp2::from_base(*v)).collect();
                        let pi: Vec<Fp2> = periodic_i.iter().map(|v| Fp2::from_base(*v)).collect();
                        for (v, cf) in air.transition_ext(&w, &pi).iter().zip(tr_coeffs) {
                            acc = acc + *cf * (*v * Fp2::from_base(scale));
                        }
                    }
                }
                let inv = &invs[p * rows.len()..(p + 1) * rows.len()];
                for (((col, _, expected), cf), di) in boundary.iter().zip(bd_coeffs).zip(inv) {
                    acc = acc + cf.mul_base((window[*col] - *expected) * *di);
                }
                out.push(acc);
            }
            out
        });
        for (b, part) in parts.into_iter().enumerate() {
            for (k, v) in part.into_iter().enumerate() {
                comp_d[c + d.blowup * (b * BLOCK + k)] = v;
            }
        }
    }
    comp_d
}
