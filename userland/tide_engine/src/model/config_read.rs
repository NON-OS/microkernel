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
//! Reading the shape: the keys a model must carry, and the optional ones
//! with the defaults llama.cpp gives them. An optional key that is present
//! but of another type is a malformed file, never a default.

use super::arch::{Arch, Experts, RopeStyle};
use super::config::{Config, MAX_HEAD_DIM};
use super::rotary;
use crate::gguf::{Gguf, GgufError};

/// The model architecture key `suffix`: None when absent, read by `read`
/// when present, and Malformed when present as another type.
pub(super) fn optional<T>(
    g: &Gguf,
    suffix: &[u8],
    read: impl Fn(&Gguf, &[u8]) -> Result<T, GgufError>,
) -> Result<Option<T>, GgufError> {
    let key = g.arch_key(suffix)?;
    if !g.has(&key) {
        return Ok(None);
    }
    read(g, &key).map(Some).map_err(|e| match e {
        GgufError::Missing => GgufError::Malformed,
        e => e,
    })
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
        let ou = |k: &[u8]| optional(g, k, |g, k| g.u32(k).map(|v| v as usize));
        let of = |k: &[u8]| optional(g, k, Gguf::f32);
        let n_embd = u(b"embedding_length")?;
        let n_head = u(b"attention.head_count")?;
        let embd = g.tensor(b"token_embd.weight").ok_or(GgufError::Missing)?;
        // A file written for absorbed latent attention gives its absorbed
        // shape as the usual keys (one KV head, the latent widths) and the
        // widths of its heads as the `_mla` keys.
        let (mla, mla_v) = (ou(b"attention.key_length_mla")?, ou(b"attention.value_length_mla")?);
        let (key, value) = (ou(b"attention.key_length")?, ou(b"attention.value_length")?);
        let head_dim = mla.or(key).unwrap_or(n_embd / n_head.max(1));
        let rope_base = of(b"rope.freq_base")?.unwrap_or(10_000.0);
        let n_rot = ou(b"rope.dimension_count")?.unwrap_or(head_dim);
        let yarn = rotary::read(g, arch, n_rot, head_dim, rope_base)?;
        let cfg = Config {
            arch,
            n_layer: u(b"block_count")?,
            n_embd,
            n_ff: u(b"feed_forward_length")?,
            n_head,
            n_head_kv: match mla {
                Some(_) => n_head,
                None => ou(b"attention.head_count_kv")?.unwrap_or(n_head),
            },
            head_dim,
            head_dim_v: match mla {
                Some(_) => mla_v.ok_or(GgufError::Malformed)?,
                None => value.unwrap_or(head_dim),
            },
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
            experts: Experts::read(g, arch)?,
            kv_rank: ou(b"attention.kv_lora_rank")?.unwrap_or(0),
            q_rank: ou(b"attention.q_lora_rank")?.unwrap_or(0),
            absorbed: arch == Arch::DeepSeek2 && g.tensor(b"blk.0.attn_kv_b.weight").is_none(),
            dense_lead: ou(b"leading_dense_block_count")?.unwrap_or(0),
        };
        let latent = (Some(cfg.kv_rank + cfg.n_rot), Some(cfg.kv_rank));
        if mla.is_some() && (arch != Arch::DeepSeek2 || (key, value) != latent) {
            return Err(GgufError::Malformed);
        }
        if arch == Arch::DeepSeek2 && (cfg.kv_rank == 0 || cfg.n_rot >= cfg.head_dim) {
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
}
