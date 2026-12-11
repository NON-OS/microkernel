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
//! IQ4_NL rows against their Q8_0 activations: the integer sum of each block
//! is the nibbles looked up in the ggml table times the activation, added as
//! ggml_vec_dot_iq4_nl_q8_0 adds it, one term a block; the result is the
//! dot product of the dequantized row to f32 precision, and every class this
//! CPU runs gives the same bits, run after run.

use super::quant_q5_more::{every_class_agrees, near, pack};
use crate::rng::Rng;
use tide_engine::quant::{f16_to_f32, f32_to_f16, Act, GgmlType};

/// kvalues_iq4nl of ggml-common.h, copied here apart from the engine.
const GGML: [i32; 16] = [-127, -104, -83, -65, -49, -35, -22, -10, 1, 13, 25, 38, 53, 69, 89, 113];

#[test]
fn iq4_nl_terms() {
    let mut r = Rng(37);
    for blocks in [1usize, 3, 8, 9] {
        let n = 32 * blocks;
        let x = r.floats(n, 2.0);
        let d = 0.0093f32;
        let dh = f16_to_f32(f32_to_f16(d));
        let v: Vec<u8> = r.bytes(n).iter().map(|b| b % 16).collect();
        let row = pack(GgmlType::IQ4NL, &v, d, 0.0);
        let act = Act::quantize(GgmlType::IQ4NL, &x);
        let Act::Q8_0 { d: da, qs, .. } = &act else { panic!("a Q8_0 activation") };
        let mut want = 0f32;
        for (b, da) in da.iter().enumerate() {
            let isum: i32 =
                (32 * b..32 * (b + 1)).map(|i| GGML[usize::from(v[i])] * qs[i] as i32).sum();
            want += isum as f32 * (dh * da);
        }
        let got = every_class_agrees(&act, &row, &format!("IQ4_NL {blocks}"));
        assert_eq!(got, want.to_bits(), "IQ4_NL {blocks}");
        near(GgmlType::IQ4NL, &act, &row, n, f32::from_bits(got));
    }
}
