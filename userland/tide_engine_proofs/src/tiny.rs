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
//! A whole model small enough to run in a test: two layers of every kind of
//! tensor the forward pass reads, in Q8_0, Q4_K and Q6_K, with seeded
//! weights. Qwen3 has per-head QK norms; Qwen2 has QKV biases; Qwen3-MoE has
//! Qwen3 attention and four experts, two used per token. A layer
//! tensors are written in name order, as llama.cpp writes them, so a
//! the experts of the mixture sit between the rest of its layer.

use crate::build::{gguf, Meta, Tensor};
use crate::quants::{k_blocks, q8_0};
use crate::rng::Rng;

pub const EMBD: u64 = 256;
pub const FF: u64 = 512;
pub const HEADS: u64 = 4;
pub const KV_HEADS: u64 = 2;
pub const HEAD_DIM: u64 = 64;
pub const VOCAB: u64 = 64;
pub const LAYERS: usize = 2;
pub const EXPERTS: u64 = 4;
pub const EXPERTS_USED: u32 = 2;
pub const EXPERT_FF: u64 = 256;

pub fn t(name: String, dims: &[u64], ty: u32, data: Vec<u8>) -> Tensor {
    Tensor { name, dims: dims.to_vec(), ty, data }
}

pub fn f32s(x: &[f32]) -> Vec<u8> {
    x.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// A Q8_0 matrix of `rows` rows of `cols`.
fn q8(r: &mut Rng, name: String, cols: u64, rows: u64) -> Tensor {
    let w = r.floats((cols * rows) as usize, 0.08);
    t(name, &[cols, rows], 8, q8_0(&w))
}

fn layer(r: &mut Rng, arch: &str, i: usize) -> Vec<Tensor> {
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

/// A tiny model metadata and tensors, before they are written.
pub fn pieces(arch: &'static str, seed: u64) -> (Vec<(&'static str, Meta)>, Vec<Tensor>) {
    let mut r = Rng(seed);
    let mut ts = vec![
        t(
            "token_embd.weight".into(),
            &[EMBD, VOCAB],
            14,
            k_blocks(&mut r, (EMBD * VOCAB) as usize, 210, &[208]),
        ),
        t("output_norm.weight".into(), &[EMBD], 0, f32s(&r.floats(EMBD as usize, 1.0))),
    ];
    if arch == "llama" {
        let factors: Vec<f32> = (0..HEAD_DIM / 2).map(|i| 1.0 + i as f32 / 8.0).collect();
        ts.push(t("rope_freqs.weight".into(), &[HEAD_DIM / 2], 0, f32s(&factors)));
    }
    for i in 0..LAYERS {
        match arch {
            "deepseek2" => ts.extend(crate::tiny_ds::layer(&mut r, i)),
            _ => ts.extend(layer(&mut r, arch, i)),
        }
    }
    let p = |k: &str| -> &'static str { Box::leak(format!("{arch}.{k}").into_boxed_str()) };
    let mut meta = vec![
        ("general.architecture", Meta::Str(arch)),
        (p("block_count"), Meta::U32(LAYERS as u32)),
        (p("context_length"), Meta::U32(128)),
        (p("embedding_length"), Meta::U32(EMBD as u32)),
        (p("feed_forward_length"), Meta::U32(FF as u32)),
        (p("attention.head_count"), Meta::U32(HEADS as u32)),
        (
            p("attention.head_count_kv"),
            Meta::U32(if arch == "deepseek2" { HEADS } else { KV_HEADS } as u32),
        ),
        (p("attention.key_length"), Meta::U32(HEAD_DIM as u32)),
        (p("rope.freq_base"), Meta::F32(1_000_000.0)),
        (p("attention.layer_norm_rms_epsilon"), Meta::F32(1e-6)),
    ];
    if arch == "deepseek2" {
        meta.extend(crate::tiny_ds::meta(&p));
    }
    if arch == "qwen3moe" {
        meta.push((p("expert_count"), Meta::U32(EXPERTS as u32)));
        meta.push((p("expert_used_count"), Meta::U32(EXPERTS_USED)));
        meta.push((p("expert_feed_forward_length"), Meta::U32(EXPERT_FF as u32)));
    }
    (meta, ts)
}

pub fn model(arch: &'static str, seed: u64) -> Vec<u8> {
    let (meta, ts) = pieces(arch, seed);
    gguf(&meta, &ts)
}
