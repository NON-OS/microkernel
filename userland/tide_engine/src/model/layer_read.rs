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
//! The tensors of a model found by name and checked against its shape.

use super::{Arch, Attn, Config, Ffn, LayerRefs, TensorRef};
use crate::gguf::{Gguf, GgufError};
use alloc::format;
use alloc::vec::Vec;

fn attn(t: &dyn Fn(&str) -> Result<TensorRef, GgufError>, c: &Config) -> Result<Attn, GgufError> {
    let (e, q, kv, hd) = (c.n_embd, c.q_dim(), c.kv_dim(), c.head_dim);
    if c.arch == Arch::DeepSeek2 {
        let (rank, nope) = (c.kv_rank, c.head_dim - c.n_rot);
        return Ok(Attn::Mla {
            q: t("attn_q.weight")?.shaped(e, q)?,
            kv_a: t("attn_kv_a_mqa.weight")?.shaped(e, rank + c.n_rot)?,
            kv_norm: t("attn_kv_a_norm.weight")?.shaped(rank, 1)?,
            kv_b: t("attn_kv_b.weight")?.shaped(rank, c.n_head * (nope + c.head_dim_v))?,
        });
    }
    Ok(Attn::Gqa {
        q: t("attn_q.weight")?.shaped(e, q)?,
        k: t("attn_k.weight")?.shaped(e, kv)?,
        v: t("attn_v.weight")?.shaped(e, c.kv_dim_v())?,
        bias: match c.arch {
            Arch::Qwen2 => Some([
                t("attn_q.bias")?.shaped(q, 1)?,
                t("attn_k.bias")?.shaped(kv, 1)?,
                t("attn_v.bias")?.shaped(kv, 1)?,
            ]),
            _ => None,
        },
        norm: match c.arch {
            Arch::Qwen3 | Arch::Qwen3Moe => Some([
                t("attn_q_norm.weight")?.shaped(hd, 1)?,
                t("attn_k_norm.weight")?.shaped(hd, 1)?,
            ]),
            _ => None,
        },
    })
}

fn ffn(
    t: &dyn Fn(&str) -> Result<TensorRef, GgufError>,
    c: &Config,
    i: usize,
) -> Result<Ffn, GgufError> {
    let e = c.n_embd;
    match c.experts.filter(|_| i >= c.dense_lead) {
        None => Ok(Ffn::Dense {
            gate: t("ffn_gate.weight")?.shaped(e, c.n_ff)?,
            up: t("ffn_up.weight")?.shaped(e, c.n_ff)?,
            down: t("ffn_down.weight")?.shaped(c.n_ff, e)?,
        }),
        Some(x) => Ok(Ffn::Moe {
            router: t("ffn_gate_inp.weight")?.shaped(e, x.count)?,
            gate: t("ffn_gate_exps.weight")?.shaped(e, x.n_ff * x.count)?,
            up: t("ffn_up_exps.weight")?.shaped(e, x.n_ff * x.count)?,
            down: t("ffn_down_exps.weight")?.shaped(x.n_ff, e * x.count)?,
            shared: match x.shared {
                0 => None,
                n => Some([
                    t("ffn_gate_shexp.weight")?.shaped(e, n * x.n_ff)?,
                    t("ffn_up_shexp.weight")?.shaped(e, n * x.n_ff)?,
                    t("ffn_down_shexp.weight")?.shaped(n * x.n_ff, e)?,
                ]),
            },
        }),
    }
}

impl LayerRefs {
    fn read(
        g: &Gguf,
        c: &Config,
        i: usize,
        rope_freqs: Option<TensorRef>,
    ) -> Result<LayerRefs, GgufError> {
        let t = |n: &str| TensorRef::find(g, format!("blk.{i}.{n}").as_bytes());
        let e = c.n_embd;
        Ok(LayerRefs {
            attn_norm: t("attn_norm.weight")?.shaped(e, 1)?,
            attn: attn(&t, c)?,
            o: t("attn_output.weight")?.shaped(c.out_dim(), e)?,
            ffn_norm: t("ffn_norm.weight")?.shaped(e, 1)?,
            rope_freqs,
            ffn: ffn(&t, c, i)?,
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
            Ok(t) => Some(t.shaped(c.n_rot / 2, 1)?),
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
