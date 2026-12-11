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
//! The tiny DeepSeek-V3: the tiny DeepSeek-V2 with a low-rank query 32
//! wide, in f32, experts scored by a sigmoid, a selection bias on each,
//! two groups of two of which a token keeps one, and the chosen weights
//! divided by their sum, then doubled.

use crate::build::{gguf, Meta};
use crate::rng::Rng;
use crate::tiny::{f32s, pieces, t, EMBD, EXPERTS, HEADS, LAYERS};
use crate::tiny_ds::HEAD_K;

/// The low-rank query width.
pub const Q_RANK: u64 = 32;

/// The selection bias of each expert in the mixture layer.
pub const BIAS: [f32; 4] = [0.0, 0.3, -0.2, 0.1];

pub fn model(seed: u64) -> Vec<u8> {
    let (mut meta, mut ts) = pieces("deepseek2", seed);
    meta.extend([
        ("deepseek2.expert_gating_func", Meta::U32(2)),
        ("deepseek2.expert_weights_norm", Meta::Bool(true)),
        ("deepseek2.expert_group_count", Meta::U32(2)),
        ("deepseek2.expert_group_used_count", Meta::U32(1)),
        ("deepseek2.attention.q_lora_rank", Meta::U32(Q_RANK as u32)),
    ]);
    ts.retain(|x| !x.name.ends_with(".attn_q.weight"));
    let mut r = Rng(seed ^ 0x5133);
    for i in 0..LAYERS {
        let w = |n: &str| format!("blk.{i}.{n}.weight");
        let a = r.floats((EMBD * Q_RANK) as usize, 0.08);
        let norm = r.floats(Q_RANK as usize, 1.0);
        let b = r.floats((Q_RANK * HEADS * HEAD_K) as usize, 0.2);
        let at = ts.iter().position(|x| x.name.starts_with(&format!("blk.{i}."))).unwrap();
        ts.insert(at, t(w("attn_q_a"), &[EMBD, Q_RANK], 0, f32s(&a)));
        ts.insert(at, t(w("attn_q_a_norm"), &[Q_RANK], 0, f32s(&norm)));
        ts.insert(at, t(w("attn_q_b"), &[Q_RANK, HEADS * HEAD_K], 0, f32s(&b)));
    }
    let at = ts.iter().position(|x| x.name.starts_with("blk.1.")).unwrap_or(ts.len());
    ts.insert(at, t("blk.1.exp_probs_b.bias".into(), &[EXPERTS], 0, f32s(&BIAS)));
    let first = ts.iter().position(|x| x.name.starts_with("blk.")).unwrap_or(ts.len());
    ts[first..].sort_by(|a, b| {
        let layer = |n: &str| n.split('.').nth(1).and_then(|l| l.parse::<usize>().ok());
        layer(&a.name).cmp(&layer(&b.name)).then(a.name.cmp(&b.name))
    });
    gguf(&meta, &ts)
}
