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
//! Which tensors a smaller mixture of experts cuts, and where every
//! tensor lands in it: the experts kept of each expert tensor, the rest
//! whole, each at the next aligned offset.

use super::cursor::GgufError;
use super::file::Gguf;
use super::rewrite::{string, Piece, Rewrite};
use alloc::vec::Vec;

/// The layer of an expert tensor (`blk.N.ffn_gate_inp`, `ffn_*_exps`,
/// `exp_probs_b`).
fn expert_layer(name: &[u8]) -> Option<usize> {
    let s = core::str::from_utf8(name).ok()?.strip_prefix("blk.")?;
    let (n, rest) = s.split_once('.')?;
    let experts = [
        "ffn_gate_inp.weight",
        "ffn_gate_exps.weight",
        "ffn_up_exps.weight",
        "ffn_down_exps.weight",
        "exp_probs_b.bias",
    ];
    experts.contains(&rest).then(|| n.parse().ok()).flatten()
}

impl Gguf {
    /// The model with the experts of layer l `keep[l]` alone. Every layer keeps
    /// as many; `count` is how many the source has.
    pub fn without_experts(
        &self,
        count_key: &[u8],
        count: usize,
        keep: &[Vec<usize>],
    ) -> Result<Rewrite, GgufError> {
        let k = keep.iter().find(|l| !l.is_empty()).map_or(0, Vec::len);
        if k == 0
            || keep.iter().any(|l| !l.is_empty() && (l.len() != k || l.iter().any(|e| *e >= count)))
        {
            return Err(GgufError::Malformed);
        }
        let align = match self.int(b"general.alignment") {
            Ok(a) => a as u64,
            Err(_) => 32,
        };
        let mut h = self.entries_with(count_key, k);
        let (mut pieces, mut at) = (Vec::new(), 0u64);
        for t in &self.tensors {
            let name = &self.head[t.name.clone()];
            let layer = expert_layer(name);
            let n_dims = t.dims.iter().rposition(|d| *d != 1).map_or(1, |i| i + 1);
            let mut dims = t.dims;
            let pad = at.div_ceil(align) * align - at;
            if pad > 0 {
                pieces.push(Piece::Zeros(pad));
            }
            let bytes = match layer {
                Some(l) => {
                    let lk = keep.get(l).filter(|x| !x.is_empty()).ok_or(GgufError::Malformed)?;
                    // The experts are the last dimension, or with a file that
                    // flattens them, the equal runs of its last dimension.
                    let last = dims[n_dims - 1];
                    if last % count as u64 != 0 {
                        return Err(GgufError::Malformed);
                    }
                    dims[n_dims - 1] = last / count as u64 * k as u64;
                    let per = t.bytes / count as u64;
                    pieces.extend(
                        lk.iter()
                            .map(|e| Piece::Copy { from: t.offset + *e as u64 * per, len: per }),
                    );
                    per * k as u64
                }
                None => {
                    pieces.push(Piece::Copy { from: t.offset, len: t.bytes });
                    t.bytes
                }
            };
            at = at.div_ceil(align) * align;
            string(&mut h, name);
            h.extend_from_slice(&(n_dims as u32).to_le_bytes());
            dims[..n_dims].iter().for_each(|d| h.extend_from_slice(&d.to_le_bytes()));
            h.extend_from_slice(&t.ty.code().to_le_bytes());
            h.extend_from_slice(&at.to_le_bytes());
            at += bytes;
        }
        let pad = (h.len() as u64).div_ceil(align) * align - h.len() as u64;
        h.resize(h.len() + pad as usize, 0);
        Ok(Rewrite { header: h, pieces })
    }
}
