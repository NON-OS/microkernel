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
//! What stays the same from wave to wave, and the reads a wave makes.

use super::{Hooks, IoError, Plan, Prefetch, Spans};
use crate::forward::Ctx;
use crate::kernels::Kernels;
use crate::model::{Config, ModelRefs, Store};
use crate::pool::Pool;

/// What stays the same from wave to wave.
pub struct Tide<'a> {
    pub pool: &'a dyn Pool,
    pub kernels: &'a Kernels,
    pub cfg: &'a Config,
    pub refs: &'a ModelRefs,
    pub plan: &'a Plan,
    pub hooks: Hooks<'a>,
}

impl Tide<'_> {
    pub(super) fn cx<'b>(&'b self, store: &'b dyn Store) -> Ctx<'b> {
        Ctx { pool: self.pool, kernels: self.kernels, store, cfg: self.cfg, refs: self.refs }
    }
}

pub(super) fn start(io: &mut dyn Prefetch, ranges: &[(u64, u64)]) {
    ranges.iter().for_each(|(s, e)| io.start(*s, *e));
}

pub(super) fn take(io: &mut dyn Prefetch, n: usize) -> Result<Spans, IoError> {
    (0..n).map(|_| io.take()).collect::<Result<_, _>>().map(Spans)
}

pub(super) fn give(io: &mut dyn Prefetch, s: Spans) {
    s.0.into_iter().for_each(|b| io.give(b));
}
