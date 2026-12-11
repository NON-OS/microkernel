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
//! The exponential of Tide (`kernels::exp`) against the expf of libm over every f32
//! from -87 to 0, the domain of the softmax: never more than two units in the
//! last place apart, and 0 below -87, where expf is below 2^-125.

use tide_engine::kernels::exp::{exp, FLOOR};

/// The units in the last place between two positive floats.
fn ulps(a: f32, b: f32) -> u32 {
    a.to_bits().abs_diff(b.to_bits())
}

#[test]
fn exp_bound() {
    let last = FLOOR.to_bits();
    let threads = 8u32;
    let span = (last - 0x8000_0000) / threads + 1;
    let worst: Vec<(u32, f32)> = std::thread::scope(|s| {
        let parts: Vec<_> = (0..threads)
            .map(|t| {
                s.spawn(move || {
                    let (from, to) =
                        (0x8000_0000 + t * span, (0x8000_0000 + (t + 1) * span).min(last + 1));
                    let mut worst = (0u32, 0f32);
                    for bits in from..to {
                        let x = f32::from_bits(bits);
                        let d = ulps(exp(x), libm::expf(x));
                        if d > worst.0 {
                            worst = (d, x);
                        }
                    }
                    worst
                })
            })
            .collect();
        parts.into_iter().map(|p| p.join().unwrap()).collect()
    });
    let (most, at) = worst.into_iter().max_by_key(|w| w.0).unwrap();
    println!("exp: at most {most} ulps from expf over [-87, 0], the most at {at}");
    assert!(most <= 2, "{most} ulps at {at}");
    assert_eq!(exp(-87.5), 0.0);
    assert_eq!(exp(f32::NEG_INFINITY), 0.0);
    assert_eq!(exp(0.0), 1.0);
}

/// Every class `exp_slice` gives the scalar `exp` bits for every 61st
/// f32 from 0 down past -87 (61 is prime, so every bit pattern low bits
/// come up).
#[test]
fn every_class_exps_as_scalar() {
    use tide_engine::kernels::exp::exp_slice;
    use tide_engine::CpuClass;
    let (first, last) = (0x8000_0000u32, 0xC2B0_0000u32);
    for class in CpuClass::ALL {
        let Some(k) = crate::cpu::table(*class) else { continue };
        let mut from = first;
        while from < last {
            let to = (from + (1 << 20)).min(last);
            let xs: Vec<f32> = (from..to).step_by(61).map(f32::from_bits).collect();
            let mut got = xs.clone();
            exp_slice(k, &mut got);
            for (x, g) in xs.iter().zip(&got) {
                assert_eq!(g.to_bits(), exp(*x).to_bits(), "{class:?} at {x}");
            }
            from = to;
        }
    }
}
