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
//! The cache 8- and 4-bit rows are the Q8_0 of ggml and Q4_0 layouts, decode
//! within half a step of their scale (and the f16 rounding of the scale),
//! and decode the same on every class.

use crate::rng::Rng;
use tide_abi::KvBits;
use tide_engine::kernels::{self, SCALAR};
use tide_engine::kv::KvFormat;
use tide_engine::quant::{f16_to_f32, f32_to_f16};
use tide_engine::CpuClass;

fn round_trip(bits: KvBits, x: &[f32]) -> (Vec<u8>, Vec<f32>) {
    let f = KvFormat::new(bits, x.len(), 64).unwrap();
    let mut row = vec![0u8; f.row_bytes()];
    f.encode(x, &mut row);
    let mut out = vec![0f32; x.len()];
    f.decode(&SCALAR, &row, 0, &mut out);
    (row, out)
}

#[test]
fn rows_are_ggml_blocks() {
    let x = Rng(41).floats(128, 3.0);
    let (row, back) = round_trip(KvBits::Q8, &x);
    assert_eq!(row.len(), 4 * 34);
    for (b, xb) in x.chunks(32).enumerate() {
        let d = f16_to_f32(f32_to_f16(xb.iter().fold(0f32, |m, v| m.max(v.abs())) / 127.0));
        assert_eq!(f16_to_f32(u16::from_le_bytes([row[34 * b], row[34 * b + 1]])), d);
        // Half a step, and the f16 rounding of the scale over 127 steps.
        let bound = d * (0.5 + 127.0 / 2048.0) + 1e-6;
        assert!(xb.iter().zip(&back[32 * b..]).all(|(v, w)| (v - w).abs() <= bound));
    }
    let (row, back) = round_trip(KvBits::Q4, &x);
    assert_eq!(row.len(), 4 * 18);
    for (b, xb) in x.chunks(32).enumerate() {
        let max = xb.iter().copied().fold(0f32, |m, v| if v.abs() > m.abs() { v } else { m });
        let d = max / -8.0;
        let stored = f16_to_f32(u16::from_le_bytes([row[18 * b], row[18 * b + 1]]));
        assert_eq!(stored, f16_to_f32(f32_to_f16(d)));
        let q = |v: f32| ((v / d + 8.5) as i32).clamp(0, 15);
        for j in 0..16 {
            let byte = row[18 * b + 2 + j];
            assert_eq!(
                ((byte & 0xf) as i32, (byte >> 4) as i32),
                (q(xb[j]), q(xb[j + 16])),
                "block {b} pair {j}"
            );
        }
        // Half a step, a whole one where a value opposite the maximum clamps
        // to 7 as in ggml, and the f16 rounding of the scale over 8 steps.
        let bound = d.abs() * (1.0 + 8.0 / 2048.0) + 1e-6;
        assert!(xb.iter().zip(&back[32 * b..]).all(|(v, w)| (v - w).abs() <= bound));
    }
}

#[test]
fn heads_decode_alone_and_alike_on_every_class() {
    let x = Rng(42).floats(256, 2.0);
    for bits in [KvBits::F16, KvBits::Q8, KvBits::Q4] {
        let f = KvFormat::new(bits, 256, 64).unwrap();
        let mut row = vec![0u8; f.row_bytes()];
        f.encode(&x, &mut row);
        let mut whole = vec![0f32; 256];
        f.decode(&SCALAR, &row, 0, &mut whole);
        for class in CpuClass::ALL {
            let Some(k) = kernels::kernels(*class) else { continue };
            for head in 0..4 {
                let mut one = vec![0f32; 64];
                f.decode(k, &row, 64 * head, &mut one);
                assert_eq!(one, whole[64 * head..64 * head + 64], "{bits:?} {class:?} head {head}");
            }
        }
    }
    assert!(KvFormat::new(KvBits::Q4, 96, 48).is_none(), "a head that is not whole blocks");
    let q4 = KvFormat::new(KvBits::Q4, 256, 64).unwrap();
    assert_eq!(
        (q4.keys().bits, q4.keys().row_bytes(), q4.row_bytes()),
        (KvBits::Q8, 8 * 34, 8 * 18),
        "4-bit values, 8-bit keys"
    );
    assert!(KvFormat::new(KvBits::F16, 96, 48).is_some());
}
