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

//! The walkthrough on a first start: three things to do, said one at a
//! time along the foot of the window, each passed by doing it. Walk; read
//! the signboard; step into the console. Esc skips it. Once it is finished
//! or skipped the terminal's preferences remember, and it is not shown
//! again.

/// How long the figure must have walked before the first step is passed.
const WALK_MS: i64 = 1200;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Step {
    Walk,
    Sign,
    Console,
    Done,
}

pub struct Guide {
    pub step: Step,
    walked_ms: i64,
    /// Finished in this session and not yet written to the preferences.
    pub finished: bool,
    /// The keys card is open (F1).
    pub card: bool,
}

impl Guide {
    pub fn new(done_before: bool) -> Guide {
        let step = if done_before { Step::Done } else { Step::Walk };
        Guide { step, walked_ms: 0, finished: false, card: false }
    }

    /// The figure walked for `ms`. True when that passed a step.
    pub fn walked(&mut self, ms: i64) -> bool {
        self.walked_ms += ms;
        self.step == Step::Walk && self.walked_ms >= WALK_MS && self.pass(Step::Walk)
    }

    /// `step` was done. A step done ahead of the one asked passes that
    /// one too, so doing things in another order never strands the guide.
    /// True when it moved on.
    pub fn pass(&mut self, step: Step) -> bool {
        if self.step == Step::Done || step < self.step {
            return false;
        }
        let next = match step {
            Step::Walk => Step::Sign,
            Step::Sign => Step::Console,
            Step::Console | Step::Done => Step::Done,
        };
        self.finished |= next == Step::Done;
        self.step = next;
        true
    }
}
