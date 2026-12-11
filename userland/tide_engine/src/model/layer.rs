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

use super::{Arch, Config, TensorRef};
use crate::gguf::{Gguf, GgufError};
use alloc::format;
use alloc::vec::Vec;

#[derive(Clone, Debug)]
pub struct LayerRefs {
    pub attn_norm: TensorRef,
    pub q: TensorRef,
    pub k: TensorRef,
    pub v: TensorRef,
    /// Q, K and V biases: Qwen2 only.
    pub qkv_bias: Option<[TensorRef; 3]>,
    /// Per-head norms of Q and K: Qwen3 only.
    pub qk_norm: Option<[TensorRef; 2]>,
    pub o: TensorRef,
    pub ffn_norm: TensorRef,
    pub ffn: Ffn,
    /// Llama 3 per-pair rotary factors, shared by every layer and read
    /// with each, as they are a few hundred bytes.
    pub rope_freqs: Option<TensorRef>,
}

/// The feed-forward part of a layer: one SwiGLU, or many experts and the
/// router that picks among them.
#[derive(Clone, Debug)]
pub enum Ffn {
    Dense {
        gate: TensorRef,
        up: TensorRef,
        down: TensorRef,
    },
    /// The rows of each expert are a contiguous run of each of the three
    /// tensors (`Experts::of`), so a wave can read only those it needs.
    Moe {
        router: TensorRef,
        gate: TensorRef,
        up: TensorRef,
        down: TensorRef,
    },
}

impl LayerRefs {
    /// Every tensor the layer reads whole: all of them for a dense layer,
    /// all but the experts for a mixture of experts.
    pub fn core(&self) -> Vec<TensorRef> {
        let mut all = Vec::from([self.attn_norm, self.q, self.k, self.v, self.o, self.ffn_norm]);
        all.extend(self.qkv_bias.iter().flatten());
        all.extend(self.qk_norm.iter().flatten());
        all.extend(self.rope_freqs);
        match &self.ffn {
            Ffn::Dense { gate, up, down } => all.extend([*gate, *up, *down]),
            Ffn::Moe { router, .. } => all.push(*router),
        }
        all
    }

    fn read(
        g: &Gguf,
        c: &Config,
        i: usize,
        rope_freqs: Option<TensorRef>,
    ) -> Result<LayerRefs, GgufError> {
        let t = |n: &str| TensorRef::find(g, format!("blk.{i}.{n}").as_bytes());
        let (e, q, kv, hd) = (c.n_embd, c.q_dim(), c.kv_dim(), c.head_dim);
        Ok(LayerRefs {
            attn_norm: t("attn_norm.weight")?.shaped(e, 1)?,
            q: t("attn_q.weight")?.shaped(e, q)?,
            k: t("attn_k.weight")?.shaped(e, kv)?,
            v: t("attn_v.weight")?.shaped(e, c.kv_dim_v())?,
            qkv_bias: match c.arch {
                Arch::Qwen2 => Some([
                    t("attn_q.bias")?.shaped(q, 1)?,
                    t("attn_k.bias")?.shaped(kv, 1)?,
                    t("attn_v.bias")?.shaped(kv, 1)?,
                ]),
                _ => None,
            },
            qk_norm: match c.arch {
                Arch::Qwen3 | Arch::Qwen3Moe => Some([
                    t("attn_q_norm.weight")?.shaped(hd, 1)?,
                    t("attn_k_norm.weight")?.shaped(hd, 1)?,
                ]),
                _ => None,
            },
            o: t("attn_output.weight")?.shaped(c.out_dim(), e)?,
            ffn_norm: t("ffn_norm.weight")?.shaped(e, 1)?,
            rope_freqs,
            ffn: match c.experts {
                None => Ffn::Dense {
                    gate: t("ffn_gate.weight")?.shaped(e, c.n_ff)?,
                    up: t("ffn_up.weight")?.shaped(e, c.n_ff)?,
                    down: t("ffn_down.weight")?.shaped(c.n_ff, e)?,
                },
                Some(x) => Ffn::Moe {
                    router: t("ffn_gate_inp.weight")?.shaped(e, x.count)?,
                    gate: t("ffn_gate_exps.weight")?.shaped(e, x.n_ff * x.count)?,
                    up: t("ffn_up_exps.weight")?.shaped(e, x.n_ff * x.count)?,
                    down: t("ffn_down_exps.weight")?.shaped(x.n_ff, e * x.count)?,
                },
            },
        })
    }
}

#[derive(Clone, Debug)]
pub struct ModelRefs {
    pub embd: TensorRef,
    pub out_norm: TensorRef,
    /// The output projection; the embedding itself when the file ties them.
    pub output: TensorRef,
    pub layers: Vec<LayerRefs>,
}

impl ModelRefs {
    pub fn read(g: &Gguf, c: &Config) -> Result<ModelRefs, GgufError> {
        let embd = TensorRef::find(g, b"token_embd.weight")?.shaped(c.n_embd, c.n_vocab)?;
        let output = match TensorRef::find(g, b"output.weight") {
            Ok(t) => t.shaped(c.n_embd, c.n_vocab)?,
            Err(GgufError::Missing) => embd,
            Err(e) => return Err(e),
        };
        let rope_freqs = match TensorRef::find(g, b"rope_freqs.weight") {
            Ok(t) => Some(t.shaped(c.head_dim / 2, 1)?),
            Err(GgufError::Missing) => None,
            Err(e) => return Err(e),
        };
        Ok(ModelRefs {
            embd,
            out_norm: TensorRef::find(g, b"output_norm.weight")?.shaped(c.n_embd, 1)?,
            output,
            layers: (0..c.n_layer)
                .map(|i| LayerRefs::read(g, c, i, rope_freqs))
                .collect::<Result<_, _>>()?,
        })
    }
}
