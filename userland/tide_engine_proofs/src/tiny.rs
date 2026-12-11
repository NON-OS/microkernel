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
//! weights. Qwen3 has per-head QK norms; Qwen2 has QKV biases.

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

fn t(name: String, dims: &[u64], ty: u32, data: Vec<u8>) -> Tensor {
    Tensor { name, dims: dims.to_vec(), ty, data }
}

fn f32s(x: &[f32]) -> Vec<u8> {
    x.iter().flat_map(|v| v.to_le_bytes()).collect()
}

pub fn model(arch: &'static str, seed: u64) -> Vec<u8> {
    let mut r = Rng(seed);
    let (q, kv) = (HEADS * HEAD_DIM, KV_HEADS * HEAD_DIM);
    let mut ts = vec![
        t(
            "token_embd.weight".into(),
            &[EMBD, VOCAB],
            14,
            k_blocks(&mut r, (EMBD * VOCAB) as usize, 210, &[208]),
        ),
        t("output_norm.weight".into(), &[EMBD], 0, f32s(&r.floats(EMBD as usize, 1.0))),
    ];
    for i in 0..LAYERS {
        let mut m = |n: &str, cols: u64, rows: u64| {
            let w = r.floats((cols * rows) as usize, 0.08);
            t(format!("blk.{i}.{n}.weight"), &[cols, rows], 8, q8_0(&w))
        };
        ts.extend([
            m("attn_q", EMBD, q),
            m("attn_k", EMBD, kv),
            m("attn_v", EMBD, kv),
            m("attn_output", q, EMBD),
        ]);
        ts.extend([m("ffn_gate", EMBD, FF), m("ffn_up", EMBD, FF)]);
        ts.push(t(
            format!("blk.{i}.ffn_down.weight"),
            &[FF, EMBD],
            12,
            k_blocks(&mut r, (FF * EMBD) as usize, 144, &[0, 2]),
        ));
        for n in ["attn_norm", "ffn_norm"] {
            ts.push(t(
                format!("blk.{i}.{n}.weight"),
                &[EMBD],
                0,
                f32s(&r.floats(EMBD as usize, 1.0)),
            ));
        }
        if arch == "qwen3" {
            for n in ["attn_q_norm", "attn_k_norm"] {
                ts.push(t(
                    format!("blk.{i}.{n}.weight"),
                    &[HEAD_DIM],
                    0,
                    f32s(&r.floats(HEAD_DIM as usize, 1.0)),
                ));
            }
        } else {
            for (n, len) in [("attn_q", q), ("attn_k", kv), ("attn_v", kv)] {
                ts.push(t(
                    format!("blk.{i}.{n}.bias"),
                    &[len],
                    0,
                    f32s(&r.floats(len as usize, 0.1)),
                ));
            }
        }
    }
    let p = |k: &str| -> &'static str { Box::leak(format!("{arch}.{k}").into_boxed_str()) };
    let meta = [
        ("general.architecture", Meta::Str(arch)),
        (p("block_count"), Meta::U32(LAYERS as u32)),
        (p("context_length"), Meta::U32(128)),
        (p("embedding_length"), Meta::U32(EMBD as u32)),
        (p("feed_forward_length"), Meta::U32(FF as u32)),
        (p("attention.head_count"), Meta::U32(HEADS as u32)),
        (p("attention.head_count_kv"), Meta::U32(KV_HEADS as u32)),
        (p("attention.key_length"), Meta::U32(HEAD_DIM as u32)),
        (p("rope.freq_base"), Meta::F32(1_000_000.0)),
        (p("attention.layer_norm_rms_epsilon"), Meta::F32(1e-6)),
    ];
    gguf(&meta, &ts)
}
