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
//! The rows a batch is made of, and the hidden states they start from.

use super::{apply_layer, Ctx};
use crate::kv::KvCache;
use crate::model::{ModelRefs, Store};
use crate::quant::dequantize_row;
use crate::tide::IoError;
use alloc::vec;
use alloc::vec::Vec;

/// One token of one session: the session cache slot and the token
/// absolute position in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub slot: usize,
    pub pos: usize,
}

/// The embedding of each token, one hidden state per row.
pub fn embed(store: &dyn Store, m: &ModelRefs, tokens: &[u32]) -> Vec<f32> {
    let (e, row_bytes) = (m.embd.row_len, m.embd.row_bytes());
    let bytes = store.bytes(&m.embd);
    let mut out = vec![0f32; tokens.len() * e];
    for (t, o) in tokens.iter().zip(out.chunks_exact_mut(e)) {
        let at = *t as usize * row_bytes;
        dequantize_row(m.embd.ty, &bytes[at..at + row_bytes], o);
    }
    out
}

/// One pass of every layer over a batch: each row token embedded, then
/// layer after layer. Returns the rows' final hidden states, or Memory
/// when the heap has no room for the attention of a row.
pub fn forward(
    cx: Ctx,
    rows: &[Row],
    tokens: &[u32],
    kvs: &mut [KvCache],
) -> Result<Vec<f32>, IoError> {
    forward_between(cx, rows, tokens, kvs, None)
}

/// `forward`, calling `between` after each layer.
pub fn forward_between(
    cx: Ctx,
    rows: &[Row],
    tokens: &[u32],
    kvs: &mut [KvCache],
    between: Option<&dyn Fn()>,
) -> Result<Vec<f32>, IoError> {
    let mut h = embed(cx.store, cx.refs, tokens);
    for layer in 0..cx.cfg.n_layer {
        apply_layer(cx, layer, rows, &mut h, kvs)?;
        if let Some(f) = between {
            f();
        }
    }
    Ok(h)
}

/// The layers `span` of a pass over the hidden states `h`: the part of a
/// pass one machine runs when a model is split between two. A layer reads
/// and writes its own rows of the caches and nothing of another layer, so
/// the spans of a pass, run in order on any machines, are the pass.
pub fn forward_span(
    cx: Ctx,
    rows: &[Row],
    h: &mut [f32],
    kvs: &mut [KvCache],
    span: core::ops::Range<usize>,
) -> Result<(), IoError> {
    span.into_iter().try_for_each(|layer| apply_layer(cx, layer, rows, h, kvs))
}
