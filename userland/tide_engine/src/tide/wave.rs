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
use super::{IoError, Plan, Prefetch, Spans, Unit, UnitKind};
use crate::forward::{apply_experts, apply_layer, attention_block, ffn_input, route, Ctx, Row};
use crate::kernels::Kernels;
use crate::kv::KvCache;
use crate::model::{ranges, Config, Ffn, ModelRefs, Store};
use crate::pool::Pool;
use crate::quant::dequantize_row;
use alloc::vec;
use alloc::vec::Vec;

/// What stays the same from wave to wave.
pub struct Tide<'a> {
    pub pool: &'a dyn Pool,
    pub kernels: &'a Kernels,
    pub cfg: &'a Config,
    pub refs: &'a ModelRefs,
    pub plan: &'a Plan,
    /// Called after each unit: where an interactive lane runs its own
    /// tokens, so a chat waits for a unit and never for a whole wave.
    pub between: Option<&'a dyn Fn()>,
}

impl Tide<'_> {
    fn cx<'b>(&'b self, store: &'b dyn Store) -> Ctx<'b> {
        Ctx { pool: self.pool, kernels: self.kernels, store, cfg: self.cfg, refs: self.refs }
    }
}

fn start(io: &mut dyn Prefetch, ranges: &[(u64, u64)]) {
    ranges.iter().for_each(|(s, e)| io.start(*s, *e));
}

fn take(io: &mut dyn Prefetch, n: usize) -> Result<Spans, IoError> {
    (0..n).map(|_| io.take()).collect::<Result<_, _>>().map(Spans)
}

fn give(io: &mut dyn Prefetch, s: Spans) {
    s.0.into_iter().for_each(|b| io.give(b));
}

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
    if let Some(u) = units.first() {
        start(io, &u.ranges);
    }
    for (i, unit) in units.iter().enumerate() {
        let next: Option<&Unit> = units.get(i + 1);
        let moe = matches!(unit.kind, UnitKind::Layer(l) if matches!(t.refs.layers[l].ffn, Ffn::Moe { .. }));
        if !moe {
            next.into_iter().for_each(|n| start(io, &n.ranges));
        }
        let core = take(io, unit.ranges.len())?;
        let cx = t.cx(&core);
        match unit.kind {
            UnitKind::Layer(l) if moe => {
                attention_block(cx, l, rows, &mut h, kvs);
                let xf = ffn_input(cx, l, &h);
                let routes = route(cx, l, &xf);
                let ffn = &t.refs.layers[l].ffn;
                let needed = routes.needed();
                let tensors: Vec<_> = c
                    .experts
                    .iter()
                    .flat_map(|m| needed.iter().filter_map(|e| m.of(ffn, *e, c.n_embd)))
                    .flatten()
                    .collect();
                let wanted = ranges(&tensors);
                start(io, &wanted);
                next.into_iter().for_each(|n| start(io, &n.ranges));
                let experts = take(io, wanted.len())?;
                let out = apply_experts(t.cx(&experts), l, &xf, &routes);
                h.iter_mut().zip(&out).for_each(|(a, b)| *a += b);
                give(io, experts);
            }
            UnitKind::Layer(l) => apply_layer(cx, l, rows, &mut h, kvs),
            UnitKind::Head { first, rows: n } => {
                head(cx, &t.plan.out_norm, &h, logits_for, first, n, &mut logits)
            }
        }
        give(io, core);
        if let Some(f) = t.between {
            f();
        }
    }
    Ok(logits)
}
