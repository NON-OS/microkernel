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
//! Runners that own their model, for a host that opens models as it is
//! asked and keeps each beside its engine: the weights in memory (`Held`),
//! or the plan and reader that stream them through the tide (`Riding`),
//! with the experts of a fitted model kept in memory beside them.

use super::runner::{Resident, Runner};
use crate::adapt::{night, Head, Lesson, Night};
use crate::forward::{Ctx, Row};
use crate::kernels::Kernels;
use crate::kv::KvCache;
use crate::model::{Config, ModelRefs, Resident as Whole};
use crate::pool::Pool;
use crate::tide::{wave, ExpertCache, Hooks, IoError, Plan, Prefetch, Tide};
use alloc::vec::Vec;

pub struct Held<P> {
    pub pool: P,
    pub kernels: &'static Kernels,
    /// The files of the model laid where `Gguf::part_starts` places them.
    pub file: Vec<u8>,
    pub cfg: Config,
    pub refs: ModelRefs,
    /// The head adapter a drafter runs with, if one was kept.
    pub head: Option<Head>,
}

impl<P: Pool> Runner for Held<P> {
    fn run(
        &mut self,
        rows: &[Row],
        tokens: &[u32],
        kvs: &mut [KvCache],
        logits_for: &[usize],
    ) -> Result<Vec<f32>, IoError> {
        let store = Whole { file: &self.file };
        let cx = Ctx {
            pool: &self.pool,
            kernels: self.kernels,
            store: &store,
            cfg: &self.cfg,
            refs: &self.refs,
        };
        Resident { head: self.head.as_ref(), ..Resident::new(cx) }
            .run(rows, tokens, kvs, logits_for)
    }

    fn bytes_streamed(&self) -> u64 {
        0
    }

    fn learn(&mut self, lessons: &[Lesson], seed: u64, model_sha256: [u8; 32]) -> Option<Night> {
        let store = Whole { file: &self.file };
        let cx = Ctx {
            pool: &self.pool,
            kernels: self.kernels,
            store: &store,
            cfg: &self.cfg,
            refs: &self.refs,
        };
        let mut n = night(cx, model_sha256, self.head.as_ref(), lessons, seed);
        if let Some(head) = n.kept.take() {
            self.head = Some(head);
            n.kept = self.head.clone();
        }
        Some(n)
    }
}

pub struct Riding<P, R> {
    pub pool: P,
    pub kernels: &'static Kernels,
    pub cfg: Config,
    pub refs: ModelRefs,
    pub plan: Plan,
    pub io: R,
    /// The experts of a fitted model, kept in memory and never read again.
    pub experts: Option<ExpertCache>,
}

impl<P: Pool, R: Prefetch> Runner for Riding<P, R> {
    fn run(
        &mut self,
        rows: &[Row],
        tokens: &[u32],
        kvs: &mut [KvCache],
        logits_for: &[usize],
    ) -> Result<Vec<f32>, IoError> {
        let t = Tide {
            pool: &self.pool,
            kernels: self.kernels,
            cfg: &self.cfg,
            refs: &self.refs,
            plan: &self.plan,
            hooks: Hooks { experts: self.experts.as_ref(), ..Hooks::default() },
        };
        wave(&t, &mut self.io, rows, tokens, kvs, logits_for)
    }

    fn bytes_streamed(&self) -> u64 {
        self.io.bytes_read()
    }
}
