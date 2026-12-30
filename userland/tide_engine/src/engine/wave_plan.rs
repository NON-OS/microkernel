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
//! Which sessions ride the next wave, and the rows they bring.

use super::{Engine, WAVE_LOGITS};
use crate::forward::Row;
use alloc::vec::Vec;
use tide_abi::Priority;

pub struct WavePlan {
    pub rows: Vec<Row>,
    pub tokens: Vec<u32>,
    /// The rows whose logits the wave returns, in order.
    pub logits_for: Vec<usize>,
    /// For each session riding: its index in the engine; how many of the
    /// logits rows are its (one for a token of its own, one more for each
    /// token its draft proposed, none when it asks for no token or writes
    /// only part of its prompt); and how many uncached tokens it writes.
    pub riders: Vec<(usize, usize, usize)>,
}

impl Engine {
    /// The sessions of one priority with work, in session order.
    fn busy(&self, priority: Priority) -> impl Iterator<Item = usize> + '_ {
        self.sessions
            .iter()
            .enumerate()
            .filter(move |(_, s)| s.busy() && s.spec.priority == priority)
            .map(|(i, _)| i)
    }

    /// The riders of a wave: every busy wave session, then busy background ones
    /// while fewer than `width` ride, in session order. Interactive
    /// sessions ride their own lane (`step_interactive`).
    pub fn chosen(&self, width: usize) -> Vec<usize> {
        let mut chosen: Vec<usize> = self.busy(Priority::Wave).collect();
        chosen.extend(self.busy(Priority::Background).take(width.saturating_sub(chosen.len())));
        chosen.sort_unstable();
        chosen
    }

    /// The riders of the interactive lane: every busy interactive session.
    pub fn chosen_interactive(&self) -> Vec<usize> {
        self.busy(Priority::Interactive).collect()
    }

    /// What each chosen session writes this wave, within the wave row
    /// budget and WAVE_LOGITS: its uncached tokens whole (and room for its
    /// draft proposals) or, for a long prompt, the part that fits; sessions
    /// past either budget wait for the next wave. A session that writes
    /// all of its tokens takes a row of logits; the proposals checked with
    /// it are held to the rest (`proposal_limits`). Returns (index, rows,
    /// whole).
    pub fn fit(&self, chosen: &[usize], budget: usize) -> Vec<(usize, usize, bool)> {
        let (mut used, mut logits) = (0, 0);
        let mut out = Vec::new();
        for &i in chosen {
            let s = &self.sessions[i];
            let (room, need) = (budget.saturating_sub(used), s.uncached().len());
            let rows = need.min(room);
            if room == 0 || (rows == need && logits == WAVE_LOGITS) {
                break;
            }
            let draft = if rows == need { (s.spec.draft_k as usize).min(room - rows) } else { 0 };
            used += rows + draft;
            logits += usize::from(rows == need);
            out.push((i, rows, rows == need));
        }
        out
    }

    /// The rows of the fitted sessions: the uncached tokens each writes,
    /// then, for those writing all of theirs, any tokens its draft proposed.
    pub fn plan_rows(&self, fitted: &[(usize, usize, bool)]) -> WavePlan {
        let mut p = WavePlan {
            rows: Vec::new(),
            tokens: Vec::new(),
            logits_for: Vec::new(),
            riders: Vec::new(),
        };
        for &(i, written, whole) in fitted {
            let s = &self.sessions[i];
            let wants =
                whole && s.request.as_ref().is_some_and(|r| (r.produced.len() as u32) < r.max_new);
            let proposed: &[u32] = if wants { &s.draft.proposed } else { &[] };
            for (k, t) in s.uncached()[..written].iter().chain(proposed).enumerate() {
                p.rows.push(Row { slot: s.slot, pos: s.cached + k });
                p.tokens.push(*t);
            }
            let logits = if wants { 1 + proposed.len() } else { 0 };
            p.logits_for.extend(p.rows.len() - logits..p.rows.len());
            p.riders.push((i, logits, written));
        }
        p
    }
}
