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

use super::arch::{Arch, Experts, RopeStyle};
use super::rotary::{self, Yarn};
use crate::gguf::{Gguf, GgufError};

/// The widest head the angle table of the rotary embedding holds.
pub const MAX_HEAD_DIM: usize = 512;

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
    /// Dimensions of a head the rotary turns: all but for DeepSeek-V2.
    pub n_rot: usize,
    pub yarn: Option<Yarn>,
    /// The attention scale of Q·K.
    pub attn_scale: f32,
    /// The latent width of DeepSeek-V2; 0 for the others.
    pub kv_rank: usize,
    /// Layers before the first mixture of experts, dense.
    pub dense_lead: usize,
}

impl Config {
    pub fn read(g: &Gguf) -> Result<Config, GgufError> {
        let arch = match g.str(b"general.architecture")? {
            b"qwen2" => Arch::Qwen2,
            b"qwen3" => Arch::Qwen3,
            b"llama" => Arch::Llama,
            b"qwen3moe" => Arch::Qwen3Moe,
            b"deepseek2" => Arch::DeepSeek2,
            _ => return Err(GgufError::Missing),
        };
        let u = |k: &[u8]| g.arch_key(k).and_then(|k| g.u32(&k)).map(|v| v as usize);
        let n_embd = u(b"embedding_length")?;
        let n_head = u(b"attention.head_count")?;
        let embd = g.tensor(b"token_embd.weight").ok_or(GgufError::Missing)?;
        let head_dim = u(b"attention.key_length").unwrap_or(n_embd / n_head.max(1));
        let rope_base = g.arch_key(b"rope.freq_base").and_then(|k| g.f32(&k)).unwrap_or(10_000.0);
        let n_rot = u(b"rope.dimension_count").unwrap_or(head_dim);
        let yarn = rotary::read(g, arch, n_rot, head_dim, rope_base);
        let cfg = Config {
            arch,
            n_layer: u(b"block_count")?,
            n_embd,
            n_ff: u(b"feed_forward_length")?,
            n_head,
            n_head_kv: u(b"attention.head_count_kv").unwrap_or(n_head),
            head_dim,
            head_dim_v: u(b"attention.value_length")
                .or_else(|_| u(b"attention.key_length"))
                .unwrap_or(n_embd / n_head.max(1)),
            n_vocab: embd.rows(),
            n_ctx: u(b"context_length")?,
            rope_base,
            n_rot,
            yarn,
            attn_scale: yarn.map_or(1.0 / libm::sqrtf(head_dim as f32), |y| y.attn_scale),
            rms_eps: g.arch_key(b"attention.layer_norm_rms_epsilon").and_then(|k| g.f32(&k))?,
            rope: match arch {
                Arch::Llama | Arch::DeepSeek2 => RopeStyle::Normal,
                _ => RopeStyle::Neox,
            },
            experts: match arch {
                Arch::Qwen3Moe | Arch::DeepSeek2 => Some(Experts {
                    count: u(b"expert_count")?,
                    used: u(b"expert_used_count")?,
                    n_ff: u(b"expert_feed_forward_length")?,
                    shared: u(b"expert_shared_count").unwrap_or(0),
                    norm: g
                        .arch_key(b"expert_weights_norm")
                        .and_then(|k| g.bool(&k))
                        .unwrap_or(arch == Arch::Qwen3Moe),
                    scale: g
                        .arch_key(b"expert_weights_scale")
                        .and_then(|k| g.f32(&k))
                        .unwrap_or(1.0),
                }),
                _ => None,
            },
            kv_rank: u(b"attention.kv_lora_rank").unwrap_or(0),
            dense_lead: u(b"leading_dense_block_count").unwrap_or(0),
        };
        if arch == Arch::DeepSeek2 && (cfg.kv_rank == 0 || cfg.n_rot >= cfg.head_dim) {
            return Err(GgufError::Malformed);
        }
        if cfg.experts.is_some_and(|x| x.used == 0 || x.used > x.count) {
            return Err(GgufError::Malformed);
        }
        let even_heads = cfg.n_head_kv != 0 && cfg.n_head.is_multiple_of(cfg.n_head_kv);
        if cfg.n_layer == 0
            || !even_heads
            || !cfg.head_dim.is_multiple_of(2)
            || !cfg.n_rot.is_multiple_of(2)
            || cfg.n_rot > cfg.head_dim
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
