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

use super::Engine;
use crate::forward::Row;
use alloc::vec::Vec;
use tide_abi::Priority;

pub struct WavePlan {
    pub rows: Vec<Row>,
    pub tokens: Vec<u32>,
    /// The rows whose logits the wave returns, in order.
    pub logits_for: Vec<usize>,
    /// For each session riding, its index in the engine and how many of the
    /// logits rows are its: one for a token of its own, one more for each
    /// token its draft proposed, none when it asks for no token.
    pub riders: Vec<(usize, usize)>,
}

impl Engine {
    /// Every busy wave or interactive session, then busy background
    /// sessions while fewer than `width` ride, in session order.
    pub fn chosen(&self, width: usize) -> Vec<usize> {
        let busy = |background: bool| {
            self.sessions
                .iter()
                .enumerate()
                .filter(move |(_, s)| {
                    s.busy() && (s.spec.priority == Priority::Background) == background
                })
                .map(|(i, _)| i)
        };
        let mut chosen: Vec<usize> = busy(false).collect();
        chosen.extend(busy(true).take(width.saturating_sub(chosen.len())));
        chosen.sort_unstable();
        chosen
    }

    /// The rows of the `chosen` sessions: the tokens of each one not yet cached,
    /// then any tokens its draft proposed.
    pub fn plan_rows(&self, chosen: &[usize]) -> WavePlan {
        let mut p = WavePlan {
            rows: Vec::new(),
            tokens: Vec::new(),
            logits_for: Vec::new(),
            riders: Vec::new(),
        };
        for &i in chosen {
            let s = &self.sessions[i];
            let wants = s.request.as_ref().is_some_and(|r| (r.produced.len() as u32) < r.max_new);
            let proposed: &[u32] = if wants { &s.draft.proposed } else { &[] };
            for (k, t) in s.uncached().iter().chain(proposed).enumerate() {
                p.rows.push(Row { slot: s.slot, pos: s.cached + k });
                p.tokens.push(*t);
            }
            let logits = if wants { 1 + proposed.len() } else { 0 };
            p.logits_for.extend(p.rows.len() - logits..p.rows.len());
            p.riders.push((i, logits));
        }
        p
    }
}
