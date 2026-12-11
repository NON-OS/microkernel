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
//! The SwiGLU gate of every class gives the bits of the expf of libm in the scalar
//! form, on every exponent of f32, on each edge of the vector path, and on
//! the values off it (tiny, large, infinite, NaN) mixed into a run.

use tide_engine::kernels::SCALAR;
use tide_engine::sample::splitmix64;
use tide_engine::CpuClass;

/// Values over every exponent and sign, then the edges of the path: |x| at
/// 2^-14 and 87.3365, the reduction thresholds 0.5 ln2 and 1.5 ln2, and
/// specials.
fn values() -> Vec<f32> {
    let mut s = 3u64;
    let mut v: Vec<f32> = (0..400_000)
        .map(|_| {
            s = splitmix64(s);
            f32::from_bits(s as u32)
        })
        .filter(|x| !x.is_nan())
        .collect();
    v.extend((0..200_000).map(|i| (i as f32 - 100_000.0) / 1000.0));
    for b in [0x3900_0000u32, 0x42ae_ac50, 0x3eb1_7218, 0x3f85_1592, 0x42b1_7218, 0x42cf_f1b5] {
        for d in -3i32..=3 {
            let m = (b as i32 + d) as u32;
            v.extend([f32::from_bits(m), -f32::from_bits(m)]);
        }
    }
    v.extend([0.0, -0.0, f32::INFINITY, f32::NEG_INFINITY, f32::NAN, f32::MIN_POSITIVE]);
    v
}

#[test]
fn every_class_gates_as_libm() {
    let g = values();
    let u: Vec<f32> = g.iter().enumerate().map(|(i, _)| 1.0 + (i % 7) as f32 * 0.25).collect();
    let mut want = vec![0f32; g.len()];
    SCALAR.gate(&g, &u, &mut want);
    let mut ran = 0;
    for class in CpuClass::ALL {
        let Some(k) = crate::cpu::table(*class) else { continue };
        // Offsets so each value lands in every lane of a run of eight.
        for skip in 0..8 {
            let mut got = vec![0f32; g.len() - skip];
            k.gate(&g[skip..], &u[skip..], &mut got);
            for (i, (a, b)) in got.iter().zip(&want[skip..]).enumerate() {
                assert_eq!(a.to_bits(), b.to_bits(), "{class:?} at {} ({})", g[skip + i], skip);
            }
        }
        ran += 1;
    }
    assert!(ran >= 1);
}
