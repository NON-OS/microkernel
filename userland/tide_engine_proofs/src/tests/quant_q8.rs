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
//! Q8_0 and Q8_K activations are quantized as the reference of ggml quantizers
//! do, and the dot product of a Q8_0 row is its blocks' exact integer sums, one
//! float term each, added in block order.

use crate::quants::q8_0;
use crate::rng::Rng;
use tide_engine::kernels::SCALAR;
use tide_engine::quant::{f16_to_f32, f32_to_f16, Act, GgmlType};

#[test]
fn q8_0_activations_follow_the_reference() {
    let x = Rng(1).floats(96, 3.0);
    let Act::Q8_0 { d, qs, .. } = Act::quantize(GgmlType::Q8_0, &x) else {
        panic!("a Q8_0 activation")
    };
    for (b, xb) in x.chunks(32).enumerate() {
        let scale = xb.iter().fold(0f32, |m, v| m.max(v.abs())) / 127.0;
        assert_eq!(d[b], f16_to_f32(f32_to_f16(scale)), "the stored scale is the f16 one");
        for (j, v) in xb.iter().enumerate() {
            assert_eq!(qs[b * 32 + j], (v * (1.0 / scale)).round() as i8);
        }
    }
    let Act::Q8_0 { d, qs, .. } = Act::quantize(GgmlType::Q8_0, &[0.0; 32]) else { unreachable!() };
    assert_eq!((d[0], qs.iter().all(|q| *q == 0)), (0.0, true), "an all-zero block");
}

#[test]
fn q8_k_activations_follow_the_reference() {
    let mut x = Rng(2).floats(512, 2.0);
    x[300] = -9.0;
    let Act::Q8K { d, qs, bsums, .. } = Act::quantize(GgmlType::Q4K, &x) else {
        panic!("a Q8_K activation")
    };
    assert_eq!(d[1], 1.0 / (-127.0 / -9.0), "the signed extreme sets the scale");
    assert_eq!(qs[300], -127);
    for (g, s) in bsums.iter().enumerate() {
        assert_eq!(*s as i32, qs[g * 16..g * 16 + 16].iter().map(|q| *q as i32).sum::<i32>());
    }
    let iscale = 1.0 / d[0];
    for (j, v) in x[..256].iter().enumerate() {
        assert_eq!(qs[j] as i32, ((iscale * v).round_ties_even() as i32).min(127));
    }
}

#[test]
fn q8_0_dot_is_exact_integer_blocks() {
    let mut r = Rng(3);
    let w = r.floats(256, 0.5);
    let x = r.floats(256, 2.0);
    let row = q8_0(&w);
    let act = Act::quantize(GgmlType::Q8_0, &x);
    let Act::Q8_0 { d, qs, .. } = &act else { unreachable!() };
    let mut want = 0f32;
    for (b, blk) in row.chunks(34).enumerate() {
        let dw = f16_to_f32(u16::from_le_bytes([blk[0], blk[1]]));
        let isum: i32 = (0..32).map(|j| blk[2 + j] as i8 as i32 * qs[b * 32 + j] as i32).sum();
        want += isum as f32 * (dw * d[b]);
    }
    assert_eq!(act.dot(&SCALAR, &row).to_bits(), want.to_bits());
    let float: f32 = w.iter().zip(&x).map(|(a, b)| a * b).sum();
    assert!((want - float).abs() < 0.05 * float.abs().max(1.0), "{want} vs {float}");
}

/// the Q8_K reference of ggml, scan and all: the first strictly larger
/// magnitude sets the scale, and every value rounds through rintf.
fn q8_k_reference(xb: &[f32]) -> (f32, Vec<i8>) {
    let (mut amax, mut max) = (0f32, 0f32);
    for v in xb {
        if v.abs() > amax {
            (amax, max) = (v.abs(), *v);
        }
    }
    if amax == 0.0 {
        return (0.0, vec![0; 256]);
    }
    let iscale = -127.0 / max;
    (1.0 / iscale, xb.iter().map(|v| (libm::rintf(iscale * v) as i32).min(127) as i8).collect())
}

#[test]
fn q8_k_blocks_match_the_reference_scan() {
    let mut r = Rng(9);
    let specials = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1e-40, -1e-38, 0.5, -0.5, 2.5];
    for k in 0..400usize {
        let mut x = r.floats(256, [1.0, 3e-38, 1e30, 40.0][k % 4]);
        // Ties of magnitude with both signs, and values on rounding ties.
        x[(k * 7) % 256] = -x[(k * 13 + 5) % 256];
        for (i, s) in specials.iter().enumerate().filter(|(i, _)| (k >> i) & 1 == 1 && k % 3 == 0) {
            x[(i * 31 + k) % 256] = *s;
        }
        let Act::Q8K { d, qs, .. } = Act::quantize(GgmlType::Q4K, &x) else { unreachable!() };
        let (want_d, want_qs) = q8_k_reference(&x);
        assert_eq!(d[0].to_bits(), want_d.to_bits(), "block {k} scale");
        assert_eq!(qs, want_qs, "block {k} values");
    }
}
