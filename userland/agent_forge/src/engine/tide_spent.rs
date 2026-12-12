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
//! What Tide spent on the questions of the forge, summed over every engine
//! it opened: a model loaded in place of another, or an engine made afresh
//! after an answer cut short, adds what the one before did and loses none.

use serde_json::{json, Value};
use tide_engine::engine::Engine as Core;

/// Waves run and the drafted tokens they kept; deterministic requests asked
/// of the memo and those it answered with no wave; and the tokens of the
/// questions, with those read from the kept prompt rather than run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Spent {
    pub waves: u64,
    pub drafted: u64,
    pub memo_asked: u64,
    pub memo_answered: u64,
    pub input: u64,
    pub held: u64,
}

impl Spent {
    /// What `core` has run since it was made.
    pub fn of(core: &Core) -> Spent {
        let status = core.status(0);
        let (memo_asked, memo_answered) = core.memo_counts();
        let (waves, drafted) = (status.waves, status.drafted_accepted);
        Spent { waves, drafted, memo_asked, memo_answered, ..Spent::default() }
    }

    fn each(self) -> [u64; 6] {
        [self.waves, self.drafted, self.memo_asked, self.memo_answered, self.input, self.held]
    }

    fn from(f: [u64; 6]) -> Spent {
        let [waves, drafted, memo_asked, memo_answered, input, held] = f;
        Spent { waves, drafted, memo_asked, memo_answered, input, held }
    }

    pub fn plus(self, o: Spent) -> Spent {
        let (a, b) = (self.each(), o.each());
        Spent::from(core::array::from_fn(|i| a[i] + b[i]))
    }

    /// What was spent after `before`, a reading taken earlier.
    pub fn since(self, before: Spent) -> Spent {
        let (a, b) = (self.each(), before.each());
        Spent::from(core::array::from_fn(|i| a[i].saturating_sub(b[i])))
    }

    /// One line of the summary of a run.
    pub fn line(&self) -> String {
        let s = self;
        let memo = format!("memo answered {} of {}", s.memo_answered, s.memo_asked);
        let held = format!("{} of {} question tokens read from the kept prompt", s.held, s.input);
        format!("  tide: {} waves kept {} drafted tokens; {memo}; {held}\n", s.waves, s.drafted)
    }

    pub fn json(&self) -> Value {
        json!({
            "waves": self.waves, "drafted": self.drafted, "memo_asked": self.memo_asked,
            "memo_answered": self.memo_answered, "input": self.input, "held": self.held,
        })
    }

    /// A reading as `json` wrote it.
    pub fn from_json(v: &Value) -> Option<Spent> {
        let f = |k: &str| v[k].as_u64();
        Some(Spent::from([
            f("waves")?,
            f("drafted")?,
            f("memo_asked")?,
            f("memo_answered")?,
            f("input")?,
            f("held")?,
        ]))
    }
}
