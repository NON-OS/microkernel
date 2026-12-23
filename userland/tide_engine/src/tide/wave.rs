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
//! One wave through a streamed model: every unit read once, each applied to
//! the rows of all the wave while the next is read. A mixture of experts' layer
//! reads its experts after its router has chosen them, only those some row
//! of the wave uses, while the next layer is read.

use super::head::head;
use super::moe_layer::moe_layer;
use super::reads::{give, start, take};
use super::{Chain, IoError, Prefetch, Tide, Unit, UnitKind};
use crate::forward::{apply_layer, Row};
use crate::kv::KvCache;
use crate::model::Ffn;
use crate::quant::dequantize_row;
use alloc::vec;
use alloc::vec::Vec;

/// Runs one wave over `rows`, the i-th carrying `tokens[i]`, and returns the
/// logits of the rows `logits_for` names, `n_vocab` each, in that order.
pub fn wave(
    t: &Tide,
    io: &mut dyn Prefetch,
    rows: &[Row],
    tokens: &[u32],
    kvs: &mut [KvCache],
    logits_for: &[usize],
) -> Result<Vec<f32>, IoError> {
    let (c, embd) = (t.cfg, &t.refs.embd);
    let mut h = vec![0f32; rows.len() * c.n_embd];
    let mut raw = vec![0u8; embd.row_bytes()];
    for (tok, out) in tokens.iter().zip(h.chunks_exact_mut(c.n_embd)) {
        io.read_at(embd.offset + *tok as u64 * embd.row_bytes() as u64, &mut raw)?;
        dequantize_row(embd.ty, &raw, out);
    }
    let mut logits = vec![0f32; logits_for.len() * c.n_vocab];
    let units = &t.plan.units;
    let held = |i: usize| t.hooks.held.and_then(|h| h.get(i));
    let chain = t.hooks.chain.map(|c| c.replace(Chain { started: false, ..c.get() }));
    let started = chain.is_some_and(|c| c.started);
    if !units.is_empty() && held(0).is_none() && !started {
        start(io, &units[0].ranges);
    }
    let last = units.len().saturating_sub(1);
    for (i, unit) in units.iter().enumerate() {
        // The next unit to read: none when it is held; after the last, the
        // first of the next wave when one follows.
        let ahead_of = |j: usize| units.get(j).filter(|_| held(j).is_none());
        let next: Option<&Unit> = match i == last && chain.is_some_and(|c| c.more) {
            true => ahead_of(0),
            false => ahead_of(i + 1),
        };
        if let (true, Some(_), Some(c)) = (i == last, next, t.hooks.chain) {
            c.set(Chain { started: true, ..c.get() });
        }
        let is_moe = |l: usize| matches!(t.refs.layers[l].ffn, Ffn::Moe { .. });
        let moe = matches!(unit.kind, UnitKind::Layer(l) if is_moe(l));
        // A held mixture of experts' layer next: its experts are read ahead.
        let ahead = match units.get(i + 1).map(|u| &u.kind) {
            Some(UnitKind::Layer(l2)) if is_moe(*l2) => held(i + 1).map(|s| (*l2, s)),
            _ => None,
        };
        if !moe {
            next.into_iter().for_each(|n| start(io, &n.ranges));
        }
        let mut read = None;
        let core = match held(i) {
            Some(c) => c,
            None => &*read.insert(take(io, unit.ranges.len())?),
        };
        let cx = t.cx(core);
        match unit.kind {
            UnitKind::Layer(l) if moe => {
                moe_layer(t, io, core, l, (rows, &mut h, kvs), next, ahead)?
            }
            UnitKind::Layer(l) => apply_layer(cx, l, rows, &mut h, kvs),
            UnitKind::Head { first, rows: n } => {
                head(cx, &t.plan.out_norm, &h, logits_for, first, n, &mut logits)
            }
        }
        if let Some(r) = read {
            give(io, r);
        }
        if let Some(f) = t.hooks.between {
            f();
        }
    }
    Ok(logits)
}
