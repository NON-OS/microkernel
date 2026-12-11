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
//! The shape of the model, as `config_read` reads it from the GGUF metadata.

use super::arch::{Arch, Experts, RopeStyle};
use super::rotary::Yarn;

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
    /// The low-rank query width of DeepSeek-V3; 0 for a whole Q.
    pub q_rank: usize,
    /// Latent attention computed absorbed, as llama.cpp does for files with
    /// a split expansion (`attn_k_b`, `attn_v_b`): the cache keeps one head
    /// of the normed latent and its turned part, not every expanded head.
    pub absorbed: bool,
    /// Layers before the first mixture of experts, dense.
    pub dense_lead: usize,
}

impl Config {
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

    /// The cache shape: KV heads, then the width of one key head and of
    /// one value head.
    pub fn cache(&self) -> (usize, usize, usize) {
        match self.absorbed {
            true => (1, self.kv_rank + self.n_rot, self.kv_rank),
            false => (self.n_head_kv, self.head_dim, self.head_dim_v),
        }
    }

    pub fn q_dim(&self) -> usize {
        self.n_head * self.head_dim
    }
}
