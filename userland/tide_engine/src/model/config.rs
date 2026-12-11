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
//! The shape of the model, read from the GGUF metadata.

use crate::gguf::{Gguf, GgufError};

/// The widest head the angle table of the rotary embedding holds.
pub const MAX_HEAD_DIM: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arch {
    /// Qwen2 and Qwen2.5: biases on Q, K and V.
    Qwen2,
    /// Qwen3: no biases, an RMS norm on each head of Q and K.
    Qwen3,
    /// Llama and the DeepSeek-R1 Llama distillation.
    Llama,
    /// Qwen3 mixture of experts: Qwen3 attention, and a router choosing
    /// a few of many feed-forward experts for each token.
    Qwen3Moe,
}

/// How rotary embedding pairs the dimensions of a head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RopeStyle {
    /// Dimension i with i + head_dim / 2: Qwen.
    Neox,
    /// Dimension 2i with 2i + 1: Llama.
    Normal,
}

/// A mixture of experts' shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Experts {
    pub count: usize,
    /// Experts each token uses.
    pub used: usize,
    /// One expert feed-forward width.
    pub n_ff: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Config {
    pub arch: Arch,
    pub n_layer: usize,
    pub n_embd: usize,
    pub n_ff: usize,
    pub n_head: usize,
    pub n_head_kv: usize,
    /// The width of a head in Q and K.
    pub head_dim: usize,
    /// The width of a head in V: the same but for DeepSeek-V2.
    pub head_dim_v: usize,
    pub n_vocab: usize,
    pub n_ctx: usize,
    pub rope_base: f32,
    pub rms_eps: f32,
    pub experts: Option<Experts>,
    pub rope: RopeStyle,
}

impl Config {
    pub fn read(g: &Gguf) -> Result<Config, GgufError> {
        let arch = match g.str(b"general.architecture")? {
            b"qwen2" => Arch::Qwen2,
            b"qwen3" => Arch::Qwen3,
            b"llama" => Arch::Llama,
            b"qwen3moe" => Arch::Qwen3Moe,
            _ => return Err(GgufError::Missing),
        };
        let u = |k: &[u8]| g.arch_key(k).and_then(|k| g.u32(&k)).map(|v| v as usize);
        let n_embd = u(b"embedding_length")?;
        let n_head = u(b"attention.head_count")?;
        let embd = g.tensor(b"token_embd.weight").ok_or(GgufError::Missing)?;
        let cfg = Config {
            arch,
            n_layer: u(b"block_count")?,
            n_embd,
            n_ff: u(b"feed_forward_length")?,
            n_head,
            n_head_kv: u(b"attention.head_count_kv").unwrap_or(n_head),
            head_dim: u(b"attention.key_length").unwrap_or(n_embd / n_head.max(1)),
            head_dim_v: u(b"attention.value_length")
                .or_else(|_| u(b"attention.key_length"))
                .unwrap_or(n_embd / n_head.max(1)),
            n_vocab: embd.rows(),
            n_ctx: u(b"context_length")?,
            rope_base: g.arch_key(b"rope.freq_base").and_then(|k| g.f32(&k)).unwrap_or(10_000.0),
            rms_eps: g.arch_key(b"attention.layer_norm_rms_epsilon").and_then(|k| g.f32(&k))?,
            rope: if arch == Arch::Llama { RopeStyle::Normal } else { RopeStyle::Neox },
            experts: match arch {
                Arch::Qwen3Moe => Some(Experts {
                    count: u(b"expert_count")?,
                    used: u(b"expert_used_count")?,
                    n_ff: u(b"expert_feed_forward_length")?,
                }),
                _ => None,
            },
        };
        if cfg.experts.is_some_and(|x| x.used == 0 || x.used > x.count) {
            return Err(GgufError::Malformed);
        }
        let even_heads = cfg.n_head_kv != 0 && cfg.n_head.is_multiple_of(cfg.n_head_kv);
        if cfg.n_layer == 0
            || !even_heads
            || !cfg.head_dim.is_multiple_of(2)
            || cfg.head_dim > MAX_HEAD_DIM
            || cfg.head_dim_v > MAX_HEAD_DIM
            || embd.row_len() != n_embd
        {
            return Err(GgufError::Malformed);
        }
        Ok(cfg)
    }

    /// Width of K and V for one position: every KV head.
    pub fn kv_dim(&self) -> usize {
        self.n_head_kv * self.head_dim
    }

    /// Width of V for one position.
    pub fn kv_dim_v(&self) -> usize {
        self.n_head_kv * self.head_dim_v
    }

    /// Width of the output of the attention: every head V.
    pub fn out_dim(&self) -> usize {
        self.n_head * self.head_dim_v
    }

    pub fn q_dim(&self) -> usize {
        self.n_head * self.head_dim
    }
}
