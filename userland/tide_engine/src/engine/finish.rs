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
//! Running a wave: the riders chosen, the draft proposing first, the
//! model runner over their rows, and their logits handed to `sampled`.

use super::copy::COPY_MAX;
use super::events::WaveDone;
use super::runner::Runner;
use super::{Engine, WAVE_LOGITS};
use crate::tide::IoError;
use alloc::vec::Vec;
use tide_abi::EndState;

impl Engine {
    /// Runs one wave: every wave session with work and background ones up
    /// to `width` riders, the draft proposing first when there is one.
    /// Returns the tokens it made.
    pub fn step(
        &mut self,
        runner: &mut dyn Runner,
        draft: Option<&mut dyn Runner>,
        width: usize,
    ) -> Result<usize, IoError> {
        let chosen = self.chosen(width);
        self.ride(runner, draft, &chosen, self.rows_per_wave)
    }

    /// Runs one step of the interactive sessions alone, between the units
    /// of a wave or on their own, and returns the tokens it made. The step
    /// carries no more rows than a wave, so a long prompt of a chat is
    /// written over several steps, as that of a wave session is.
    pub fn step_interactive(
        &mut self,
        runner: &mut dyn Runner,
        draft: Option<&mut dyn Runner>,
    ) -> Result<usize, IoError> {
        let chosen = self.chosen_interactive();
        self.ride(runner, draft, &chosen, self.rows_per_wave)
    }

    fn ride(
        &mut self,
        runner: &mut dyn Runner,
        draft: Option<&mut dyn Runner>,
        chosen: &[usize],
        budget: usize,
    ) -> Result<usize, IoError> {
        let fitted = self.fit(chosen, budget);
        let proposals = self.proposal_limits(&fitted, budget, draft.is_some());
        let riders: Vec<usize> = fitted.iter().map(|&(i, _, _)| i).collect();
        if let Some(d) = draft {
            if let Err(e) = self.propose(d, &proposals) {
                return self.no_room(&riders, e);
            }
        }
        self.propose_copies(&proposals);
        let plan = self.plan_rows(&fitted);
        if plan.rows.is_empty() {
            return Ok(0);
        }
        // The room held for the wave is given to it, and taken again after.
        let held = core::mem::take(&mut self.held).capacity();
        let ran = runner.run(&plan.rows, &plan.tokens, &mut self.kvs, &plan.logits_for);
        if held > 0 {
            let _ = self.held.try_reserve_exact(held);
        }
        let logits = match ran {
            Ok(logits) => logits,
            Err(e) => return self.no_room(&riders, e),
        };
        self.waves += 1;
        let made = self.finish(&plan, &logits);
        let n = |v: usize| v.min(u32::MAX as usize) as u32;
        let (sessions, rows, tokens) = (n(plan.riders.len()), n(plan.rows.len()), n(made));
        self.last_wave = Some(WaveDone { wave: self.waves, sessions, rows, tokens });
        Ok(made)
    }

    /// A wave the heap had no room for (Memory): the caches of every rider
    /// cut back to the positions they held before it, and their running
    /// requests ended with EndState::Memory, so each session is as it was
    /// before the wave and takes a new request. A draft cache needs no cut:
    /// its next pass writes from the positions it is known to hold. Any
    /// other fault is handed back as it came.
    fn no_room(&mut self, riders: &[usize], e: IoError) -> Result<usize, IoError> {
        if e != IoError::Memory {
            return Err(e);
        }
        for &i in riders {
            let (slot, cached) = (self.sessions[i].slot, self.sessions[i].cached);
            self.kvs[slot].truncate(cached);
            let spec = self.sessions[i].spec;
            let base = self.base_for(&spec);
            let s = &mut self.sessions[i];
            s.draft.proposed.clear();
            if let Some(r) = s.request.as_mut().filter(|r| r.running()) {
                r.state = EndState::Memory;
                let (id, receipt) = (r.id, r.receipt(&base));
                self.keep_receipt(id, receipt);
            }
        }
        Ok(0)
    }

    /// Give whole riders a share of the rows left after their uncached tokens.
    /// Both draft sources use the same allowance because copies are a fallback.
    fn proposal_limits(
        &mut self,
        fitted: &[(usize, usize, bool)],
        budget: usize,
        has_runner: bool,
    ) -> Vec<(usize, usize)> {
        let has_model = has_runner && self.draft.is_some();
        let mut spare = fitted.iter().fold(budget, |left, &(_, rows, _)| left.saturating_sub(rows));
        // Every whole rider gives a row of logits, and so does each draft token.
        let whole = fitted.iter().filter(|&&(_, _, whole)| whole).count();
        spare = spare.min(WAVE_LOGITS.saturating_sub(whole));
        fitted
            .iter()
            .filter(|&&(_, _, whole)| whole)
            .map(|&(i, _, _)| {
                let s = &mut self.sessions[i];
                let model = if has_model { s.spec.draft_k as usize } else { 0 };
                let copy = if s.sources.is_empty() { 0 } else { COPY_MAX };
                let limit = spare.min(model.max(copy));
                spare -= limit;
                s.draft.proposed.truncate(limit);
                (i, limit)
            })
            .collect()
    }
}
