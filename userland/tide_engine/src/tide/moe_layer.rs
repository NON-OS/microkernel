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
//! A mixture of experts' layer on the tide: attention from the layer
//! read, the rows routed, then only the experts some row chose read (those
//! a fitted model keeps come from memory) while the next unit is read.

use super::reads::{give, start, take};
use super::{IoError, Prefetch, ReadOrKept, Spans, Tide, Unit};
use crate::forward::{add_shared, apply_experts, attention_block, ffn_input, route, Row};
use crate::kv::KvCache;
use crate::model::ranges;
use alloc::vec::Vec;

/// A wave rows, their hidden states and their caches.
pub(super) type Rows<'r> = (&'r [Row], &'r mut [f32], &'r mut [KvCache]);

pub(super) fn moe_layer(
    t: &Tide,
    io: &mut dyn Prefetch,
    core: &Spans,
    l: usize,
    (rows, h, kvs): Rows,
    next: Option<&Unit>,
) -> Result<(), IoError> {
    let (c, cx) = (t.cfg, t.cx(core));
    attention_block(cx, l, rows, h, kvs);
    let xf = ffn_input(cx, l, h);
    let routes = route(cx, l, &xf);
    if let Some(p) = t.hooks.profile {
        p.borrow_mut().record(l, &routes);
    }
    let (ffn, kept) = (&t.refs.layers[l].ffn, t.hooks.experts);
    let needed: Vec<usize> =
        routes.needed().into_iter().filter(|e| !kept.is_some_and(|k| k.has(l, *e))).collect();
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
    let mut out = apply_experts(t.cx(&ReadOrKept { read: &experts, kept }), l, &xf, &routes);
    add_shared(cx, l, &xf, &mut out);
    h.iter_mut().zip(&out).for_each(|(a, b)| *a += b);
    give(io, experts);
    Ok(())
}
