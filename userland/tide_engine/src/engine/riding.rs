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

//! A model streamed through the tide for its engine: the plan, the reader
//! and the experts of a fitted model kept in memory, its waves chained so
//! each reads the first unit of the next while it computes its head.

use super::runner::Runner;
use crate::forward::Row;
use crate::kernels::Kernels;
use crate::kv::KvCache;
use crate::model::{Config, ModelRefs};
use crate::pool::Pool;
use crate::tide::{wave, Chain, ExpertCache, Hooks, IoError, Plan, Prefetch, Tide};
use alloc::vec::Vec;
use core::cell::Cell;

pub struct Riding<P, R> {
    pub pool: P,
    pub kernels: &'static Kernels,
    pub cfg: Config,
    pub refs: ModelRefs,
    pub plan: Plan,
    pub io: R,
    /// The experts of a fitted model, kept in memory and never read again.
    pub experts: Option<ExpertCache>,
    chain: Cell<Chain>,
}

impl<P, R> Riding<P, R> {
    /// `plan` read by `io` on `pool`, with `experts` kept in memory.
    pub fn new(
        (pool, kernels): (P, &'static Kernels),
        (cfg, refs, plan): (Config, ModelRefs, Plan),
        io: R,
        experts: Option<ExpertCache>,
    ) -> Riding<P, R> {
        // The engine rides wave after wave on this reader alone, so another
        // always follows; one gone idle leaves its first unit for the next.
        let chain = Cell::new(Chain { more: true, started: false });
        Riding { pool, kernels, cfg, refs, plan, io, experts, chain }
    }
}

impl<P: Pool, R: Prefetch> Runner for Riding<P, R> {
    fn run(
        &mut self,
        rows: &[Row],
        tokens: &[u32],
        kvs: &mut [KvCache],
        logits_for: &[usize],
    ) -> Result<Vec<f32>, IoError> {
        let hooks =
            Hooks { experts: self.experts.as_ref(), chain: Some(&self.chain), ..Hooks::default() };
        let t = Tide {
            pool: &self.pool,
            kernels: self.kernels,
            cfg: &self.cfg,
            refs: &self.refs,
            plan: &self.plan,
            hooks,
        };
        wave(&t, &mut self.io, rows, tokens, kvs, logits_for)
    }

    fn bytes_streamed(&self) -> u64 {
        self.io.bytes_read()
    }
}
