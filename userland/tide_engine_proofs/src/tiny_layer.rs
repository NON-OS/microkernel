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
//! One layer of a tiny dense or mixture model, by architecture: Llama
//! with neither QKV biases nor QK norms, Qwen2 with biases, Qwen3 with
//! norms, Qwen3-MoE with four experts.

use crate::build::Tensor;
use crate::quants::{k_blocks, q8_0};
use crate::rng::Rng;
use crate::tiny::{f32s, t, EMBD, EXPERTS, EXPERT_FF, FF, HEADS, HEAD_DIM, KV_HEADS};

/// A Q8_0 matrix of `rows` rows of `cols`.
fn q8(r: &mut Rng, name: String, cols: u64, rows: u64) -> Tensor {
    let w = r.floats((cols * rows) as usize, 0.08);
    t(name, &[cols, rows], 8, q8_0(&w))
}

pub fn layer(r: &mut Rng, arch: &str, i: usize) -> Vec<Tensor> {
    let (q, kv) = (HEADS * HEAD_DIM, KV_HEADS * HEAD_DIM);
    let w = |n: &str| format!("blk.{i}.{n}.weight");
    let mut ts = vec![
        q8(r, w("attn_q"), EMBD, q),
        q8(r, w("attn_k"), EMBD, kv),
        q8(r, w("attn_v"), EMBD, kv),
        q8(r, w("attn_output"), q, EMBD),
    ];
    for n in ["attn_norm", "ffn_norm"] {
        ts.push(t(w(n), &[EMBD], 0, f32s(&r.floats(EMBD as usize, 1.0))));
    }
    if arch == "llama" {
        // Llama: neither QKV biases nor QK norms.
    } else if arch == "qwen2" {
        for (n, len) in [("attn_q", q), ("attn_k", kv), ("attn_v", kv)] {
            ts.push(t(format!("blk.{i}.{n}.bias"), &[len], 0, f32s(&r.floats(len as usize, 0.1))));
        }
    } else {
        for n in ["attn_q_norm", "attn_k_norm"] {
            ts.push(t(w(n), &[HEAD_DIM], 0, f32s(&r.floats(HEAD_DIM as usize, 1.0))));
        }
    }
    if arch == "qwen3moe" {
        ts.push(t(
            w("ffn_gate_inp"),
            &[EMBD, EXPERTS],
            0,
            f32s(&r.floats((EMBD * EXPERTS) as usize, 0.5)),
        ));
        ts.push(q8(r, w("ffn_gate_exps"), EMBD, EXPERT_FF * EXPERTS));
        ts.push(q8(r, w("ffn_up_exps"), EMBD, EXPERT_FF * EXPERTS));
        let down = k_blocks(r, (EXPERT_FF * EMBD * EXPERTS) as usize, 144, &[0, 2]);
        ts.push(t(w("ffn_down_exps"), &[EXPERT_FF, EMBD, EXPERTS], 12, down));
    } else {
        ts.extend([q8(r, w("ffn_gate"), EMBD, FF), q8(r, w("ffn_up"), EMBD, FF)]);
        ts.push(t(w("ffn_down"), &[FF, EMBD], 12, k_blocks(r, (FF * EMBD) as usize, 144, &[0, 2])));
    }
    ts.sort_by(|a, b| a.name.cmp(&b.name));
    ts
}
