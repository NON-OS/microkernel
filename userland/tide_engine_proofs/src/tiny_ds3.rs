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
//! divided by their sum, then doubled. Its latent expansion is in f32, so
//! `split` writes the same weights as `attn_k_b` and `attn_v_b`.

use crate::build::{gguf, Meta, Tensor};
use crate::rng::Rng;
use crate::tiny::{f32s, pieces, t, EMBD, EXPERTS, HEADS, LAYERS};
use crate::tiny_ds::{HEAD_K, HEAD_V, RANK, ROT};

/// The low-rank query width.
pub const Q_RANK: u64 = 32;

/// The selection bias of each expert in the mixture layer.
pub const BIAS: [f32; 4] = [0.0, 0.3, -0.2, 0.1];

/// Tensors from `blk.` on in layer order, by name within a layer.
fn order(ts: &mut [Tensor]) {
    let first = ts.iter().position(|x| x.name.starts_with("blk.")).unwrap_or(ts.len());
    ts[first..].sort_by(|a, b| {
        let layer = |n: &str| n.split('.').nth(1).and_then(|l| l.parse::<usize>().ok());
        layer(&a.name).cmp(&layer(&b.name)).then(a.name.cmp(&b.name))
    });
}

fn pieces3(seed: u64) -> (Vec<(&'static str, Meta)>, Vec<Tensor>) {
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
    for x in ts.iter_mut().filter(|x| x.name.ends_with(".attn_kv_b.weight")) {
        let n = (RANK * HEADS * (HEAD_K - ROT + HEAD_V)) as usize;
        (x.ty, x.data) = (0, f32s(&r.floats(n, 0.08)));
    }
    order(&mut ts);
    (meta, ts)
}

pub fn model(seed: u64) -> Vec<u8> {
    let (meta, ts) = pieces3(seed);
    gguf(&meta, &ts)
}

/// The same model with each `attn_kv_b` written as `attn_k_b`, the K rows
/// of each head transposed, and `attn_v_b`, the V rows of each head, and
/// the shape keys as a converter for absorbed attention writes them: one
/// KV head, the latent widths, and the head widths as the `_mla` keys.
pub fn split(seed: u64) -> Vec<u8> {
    split_edited(seed, &|_| {})
}

/// A model metadata: (key, value) in the order written.
pub type Metas = Vec<(&'static str, Meta)>;

/// `split` with its metadata passed through `edit` before it is written.
pub fn split_edited(seed: u64, edit: &dyn Fn(&mut Metas)) -> Vec<u8> {
    let (mut meta, mut ts) = pieces3(seed);
    let shape =
        ["head_count_kv", "key_length", "value_length"].map(|k| format!("deepseek2.attention.{k}"));
    meta.retain(|(k, _)| !shape.iter().any(|s| s == k));
    meta.extend([
        ("deepseek2.attention.head_count_kv", Meta::U32(1)),
        ("deepseek2.attention.key_length", Meta::U32((RANK + ROT) as u32)),
        ("deepseek2.attention.value_length", Meta::U32(RANK as u32)),
        ("deepseek2.attention.key_length_mla", Meta::U32(HEAD_K as u32)),
        ("deepseek2.attention.value_length_mla", Meta::U32(HEAD_V as u32)),
    ]);
    let (rank, nope, hv) = (RANK as usize, (HEAD_K - ROT) as usize, HEAD_V as usize);
    let whole: Vec<Tensor> = ts.extract_if(.., |x| x.name.ends_with(".attn_kv_b.weight")).collect();
    for x in whole {
        let w: Vec<f32> =
            x.data.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
        let (mut k, mut v) = (Vec::new(), Vec::new());
        for head in w.chunks_exact(rank * (nope + hv)) {
            k.extend((0..rank).flat_map(|r| (0..nope).map(move |d| head[d * rank + r])));
            v.extend_from_slice(&head[nope * rank..]);
        }
        let name = |n: &str| x.name.replace("attn_kv_b", n);
        ts.push(t(name("attn_k_b"), &[nope as u64, RANK, HEADS], 0, f32s(&k)));
        ts.push(t(name("attn_v_b"), &[RANK, hv as u64, HEADS], 0, f32s(&v)));
    }
    order(&mut ts);
    edit(&mut meta);
    gguf(&meta, &ts)
}
