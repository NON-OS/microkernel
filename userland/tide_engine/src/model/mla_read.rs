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
//! The tensors of a latent-attention layer: Q whole or low rank, the
//! latent, and its expansion whole or split.

use super::{Attn, Config, Expand, TensorRef};
use crate::gguf::GgufError;

pub(super) fn mla(
    t: &dyn Fn(&str) -> Result<TensorRef, GgufError>,
    c: &Config,
) -> Result<Attn, GgufError> {
    let (e, q, rank, qr) = (c.n_embd, c.q_dim(), c.kv_rank, c.q_rank);
    let (nope, hv, heads) = (c.head_dim - c.n_rot, c.head_dim_v, c.n_head);
    Ok(Attn::Mla {
        q: match qr {
            0 => t("attn_q.weight")?.shaped(e, q)?,
            _ => t("attn_q_b.weight")?.shaped(qr, q)?,
        },
        q_a: match qr {
            0 => None,
            _ => Some([
                t("attn_q_a.weight")?.shaped(e, qr)?,
                t("attn_q_a_norm.weight")?.shaped(qr, 1)?,
            ]),
        },
        kv_a: t("attn_kv_a_mqa.weight")?.shaped(e, rank + c.n_rot)?,
        kv_norm: t("attn_kv_a_norm.weight")?.shaped(rank, 1)?,
        kv_b: match t("attn_kv_b.weight") {
            Ok(w) => Expand::Whole(w.shaped(rank, heads * (nope + hv))?),
            Err(GgufError::Missing) => Expand::Split {
                k: t("attn_k_b.weight")?.shaped(nope, heads * rank)?,
                v: t("attn_v_b.weight")?.shaped(rank, heads * hv)?,
            },
            Err(err) => return Err(err),
        },
    })
}
