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
//! Every tensor of every layer, found and shape-checked once at open.

use super::TensorRef;
use alloc::vec::Vec;

#[derive(Clone, Debug)]
pub struct LayerRefs {
    pub attn_norm: TensorRef,
    pub attn: Attn,
    pub o: TensorRef,
    pub ffn_norm: TensorRef,
    pub ffn: Ffn,
    /// Llama 3 per-pair rotary factors, shared by every layer and read
    /// with each, as they are a few hundred bytes.
    pub rope_freqs: Option<TensorRef>,
}

#[derive(Clone, Debug)]
pub enum Attn {
    /// Q, K and V projections, K and V shared by groups of the heads of Q.
    Gqa {
        q: TensorRef,
        k: TensorRef,
        v: TensorRef,
        /// Q, K and V biases: Qwen2 only.
        bias: Option<[TensorRef; 3]>,
        /// Per-head norms of Q and K: Qwen3 only.
        norm: Option<[TensorRef; 2]>,
    },
    /// The latent attention of DeepSeek-V2: Q, a compressed latent with the
    /// rotary part of the K of every head beside it (`kv_a`), the norm of the latent,
    /// and its expansion to each head unturned K and its V (`kv_b`).
    /// DeepSeek-V3 makes Q low rank: `q` then applies to the input through
    /// `q_a` and its norm.
    Mla {
        q: TensorRef,
        q_a: Option<[TensorRef; 2]>,
        kv_a: TensorRef,
        kv_norm: TensorRef,
        kv_b: Expand,
    },
}

/// How the latent expands to the unturned K and the V of every head: one
/// tensor of both (`attn_kv_b`), or as newer DeepSeek-V3 conversions write
/// it, `attn_k_b` (for each head, a row of unturned K per latent value)
/// and `attn_v_b` (for each head, the V rows).
#[derive(Clone, Copy, Debug)]
pub enum Expand {
    Whole(TensorRef),
    Split { k: TensorRef, v: TensorRef },
}

#[derive(Clone, Debug)]
pub enum Ffn {
    Dense {
        gate: TensorRef,
        up: TensorRef,
        down: TensorRef,
    },
    /// The rows of each expert are a contiguous run of each of the three
    /// tensors (`Experts::of`), so a wave can read only those it needs.
    /// DeepSeek-V2 adds shared experts every token goes through, one
    /// feed-forward of their combined width; DeepSeek-V3 adds a bias each
    /// expert score takes when experts are chosen, not when weighed.
    Moe {
        router: TensorRef,
        bias: Option<TensorRef>,
        gate: TensorRef,
        up: TensorRef,
        down: TensorRef,
        shared: Option<[TensorRef; 3]>,
    },
}

impl LayerRefs {
    /// Every tensor the layer reads whole: all of them for a dense layer,
    /// all but the routed experts for a mixture of experts.
    pub fn core(&self) -> Vec<TensorRef> {
        let mut all = Vec::from([self.attn_norm, self.o, self.ffn_norm]);
        match &self.attn {
            Attn::Gqa { q, k, v, bias, norm } => {
                all.extend([*q, *k, *v]);
                all.extend(bias.iter().flatten());
                all.extend(norm.iter().flatten());
            }
            Attn::Mla { q, q_a, kv_a, kv_norm, kv_b } => {
                all.extend([*q, *kv_a, *kv_norm]);
                match kv_b {
                    Expand::Whole(w) => all.push(*w),
                    Expand::Split { k, v } => all.extend([*k, *v]),
                }
                all.extend(q_a.iter().flatten());
            }
        }
        all.extend(self.rope_freqs);
        match &self.ffn {
            Ffn::Dense { gate, up, down } => all.extend([*gate, *up, *down]),
            Ffn::Moe { router, bias, shared, .. } => {
                all.push(*router);
                all.extend(bias);
                all.extend(shared.iter().flatten());
            }
        }
        all
    }
}
