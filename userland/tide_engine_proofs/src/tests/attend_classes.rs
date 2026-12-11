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
//! One attention head (`kernels::attend::head`) on every class this CPU
//! runs gives the bits of the scalar class: key counts that leave every tail of
//! eight, and key and value lengths that are and are not multiples of 8.

use crate::rng::Rng;
use tide_engine::kernels::attend::{head, heads};
use tide_engine::kernels::SCALAR;
use tide_engine::CpuClass;

#[test]
fn every_class_attends_as_scalar() {
    let mut r = Rng(57);
    let mut ran = 0;
    for (hd, hv) in [(128, 128), (64, 100), (12, 12), (40, 8)] {
        for n in [1usize, 7, 8, 9, 16, 31, 64] {
            let q = r.floats(hd, 1.0);
            let (ks, vs) = (r.floats(n * hd, 1.0), r.floats(n * hv, 2.0));
            let mut want = vec![0f32; hv];
            head(&SCALAR, &q, &ks, &vs, 0.125, &mut want);
            for class in CpuClass::ALL {
                let Some(k) = crate::cpu::table(*class) else { continue };
                let mut got = vec![0f32; hv];
                head(k, &q, &ks, &vs, 0.125, &mut got);
                let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                assert_eq!(bits(&got), bits(&want), "{class:?} hd {hd} hv {hv} n {n}");
                ran += 1;
            }
        }
    }
    assert!(ran > 0);
}

/// Many queries of one cache head at once, each reaching its own number of
/// keys, give on every class each query bits as `head` alone gives them.
#[test]
fn many_queries_attend_as_each_alone() {
    let mut r = Rng(59);
    // Uneven reaches, and reaches in equal pairs, which the AVX-512
    // classes take two queries at a time.
    let reaches: [&[usize]; 3] =
        [&[37, 1, 8, 9, 16, 30, 37, 2], &[37, 37, 9, 9, 30, 30, 8, 8], &[37, 37, 37]];
    for ((hd, hv), upto) in
        [(128, 128), (64, 100), (12, 12)].into_iter().flat_map(|d| reaches.map(|u| (d, u)))
    {
        let n = 37;
        let qs = r.floats(upto.len() * hd, 1.0);
        let (ks, vs) = (r.floats(n * hd, 1.0), r.floats(n * hv, 2.0));
        let mut want = vec![0f32; upto.len() * hv];
        for (i, u) in upto.iter().enumerate() {
            let o = &mut want[i * hv..(i + 1) * hv];
            head(&SCALAR, &qs[i * hd..(i + 1) * hd], &ks[..u * hd], &vs[..u * hv], 0.125, o);
        }
        for class in CpuClass::ALL {
            let Some(k) = crate::cpu::table(*class) else { continue };
            let mut got = vec![0f32; upto.len() * hv];
            heads(k, &qs, &ks, &vs, upto, 0.125, &mut got);
            let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
            assert_eq!(bits(&got), bits(&want), "{class:?} hd {hd} hv {hv}");
        }
    }
}
