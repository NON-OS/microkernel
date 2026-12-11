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
//! the rows of all the wave while the next is read.

use super::{IoError, Plan, Prefetch, UnitKind};
use crate::forward::{apply_layer, matmul, rms_norm, Ctx, Row};
use crate::kernels::Kernels;
use crate::kv::KvCache;
use crate::model::{Config, ModelRefs};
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
    let mut x = vec![0f32; logits_for.len() * c.n_embd];
    let mut logits = vec![0f32; logits_for.len() * c.n_vocab];
    let units = &t.plan.units;
    if let Some(u) = units.first() {
        io.start(u.start, u.end);
    }
    for (i, unit) in units.iter().enumerate() {
        if let Some(next) = units.get(i + 1) {
            io.start(next.start, next.end);
        }
        let buf = io.take()?;
        let cx = Ctx { pool: t.pool, kernels: t.kernels, store: &buf, cfg: c, refs: t.refs };
        match unit.kind {
            UnitKind::Layer(l) => apply_layer(cx, l, rows, &mut h, kvs),
            UnitKind::Head { first, rows: n } => {
                if first == 0 {
                    for (r, o) in logits_for.iter().zip(x.chunks_exact_mut(c.n_embd)) {
                        rms_norm(
                            &h[r * c.n_embd..(r + 1) * c.n_embd],
                            &t.plan.out_norm,
                            c.rms_eps,
                            o,
                        );
                    }
                }
                let part = matmul(cx, &t.refs.output.row_range(first, n), &x);
                for (row, p) in logits.chunks_exact_mut(c.n_vocab).zip(part.chunks_exact(n)) {
                    row[first..first + n].copy_from_slice(p);
                }
            }
        }
        io.give(buf);
        if let Some(f) = t.between {
            f();
        }
    }
    Ok(logits)
}
