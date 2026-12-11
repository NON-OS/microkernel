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
//! The tiny DeepSeek-V2: latent attention (a 64-wide latent, heads 64 wide
//! in K of which 16 turn, 32 wide in V), YaRN stretched 4 times past 32
//! positions, a dense first layer, then four experts, two used, beside one
//! shared expert, the chosen weights doubled and not renormalized.

use crate::build::{Meta, Tensor};
use crate::quants::{k_blocks, q8_0};
use crate::rng::Rng;
use crate::tiny::{f32s, t, EMBD, EXPERTS, EXPERT_FF, FF, HEADS};

pub const HEAD_K: u64 = 64;
pub const HEAD_V: u64 = 32;
pub const ROT: u64 = 16;
pub const RANK: u64 = 64;

fn q8(r: &mut Rng, name: String, cols: u64, rows: u64) -> Tensor {
    t(name, &[cols, rows], 8, q8_0(&r.floats((cols * rows) as usize, 0.08)))
}

pub fn layer(r: &mut Rng, i: usize) -> Vec<Tensor> {
    let w = |n: &str| format!("blk.{i}.{n}.weight");
    let mut ts = vec![
        q8(r, w("attn_q"), EMBD, HEADS * HEAD_K),
        q8(r, w("attn_kv_a_mqa"), EMBD, RANK + ROT),
        q8(r, w("attn_kv_b"), RANK, HEADS * (HEAD_K - ROT + HEAD_V)),
        q8(r, w("attn_output"), HEADS * HEAD_V, EMBD),
        t(w("attn_kv_a_norm"), &[RANK], 0, f32s(&r.floats(RANK as usize, 1.0))),
    ];
    for n in ["attn_norm", "ffn_norm"] {
        ts.push(t(w(n), &[EMBD], 0, f32s(&r.floats(EMBD as usize, 1.0))));
    }
    if i == 0 {
        ts.extend([q8(r, w("ffn_gate"), EMBD, FF), q8(r, w("ffn_up"), EMBD, FF)]);
        ts.push(t(w("ffn_down"), &[FF, EMBD], 12, k_blocks(r, (FF * EMBD) as usize, 144, &[0, 2])));
    } else {
        ts.push(t(
            w("ffn_gate_inp"),
            &[EMBD, EXPERTS],
            0,
            f32s(&r.floats((EMBD * EXPERTS) as usize, 0.5)),
        ));
        ts.push(q8(r, w("ffn_gate_exps"), EMBD, EXPERT_FF * EXPERTS));
        ts.push(q8(r, w("ffn_up_exps"), EMBD, EXPERT_FF * EXPERTS));
        ts.push(q8(r, w("ffn_down_exps"), EXPERT_FF, EMBD * EXPERTS));
        ts.extend([
            q8(r, w("ffn_gate_shexp"), EMBD, EXPERT_FF),
            q8(r, w("ffn_up_shexp"), EMBD, EXPERT_FF),
        ]);
        ts.push(q8(r, w("ffn_down_shexp"), EXPERT_FF, EMBD));
    }
    ts.sort_by(|a, b| a.name.cmp(&b.name));
    ts
}

pub fn meta(p: &dyn Fn(&str) -> &'static str) -> Vec<(&'static str, Meta)> {
    vec![
        (p("attention.value_length"), Meta::U32(HEAD_V as u32)),
        (p("attention.kv_lora_rank"), Meta::U32(RANK as u32)),
        (p("rope.dimension_count"), Meta::U32(ROT as u32)),
        (p("leading_dense_block_count"), Meta::U32(1)),
        (p("expert_count"), Meta::U32(EXPERTS as u32)),
        (p("expert_used_count"), Meta::U32(2)),
        (p("expert_feed_forward_length"), Meta::U32(EXPERT_FF as u32)),
        (p("expert_shared_count"), Meta::U32(1)),
        (p("expert_weights_scale"), Meta::F32(2.0)),
        (p("rope.scaling.type"), Meta::Str("yarn")),
        (p("rope.scaling.factor"), Meta::F32(4.0)),
        (p("rope.scaling.original_context_length"), Meta::U32(32)),
        (p("rope.scaling.yarn_log_multiplier"), Meta::F32(0.0707)),
    ]
}
