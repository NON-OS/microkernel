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

//! The ANS started again after a stop, as sleep and wake need. Only a stop
//! that left nothing behind allows it: no memory kept and no read still out,
//! so nothing of the last run can reach what the next one is given. After any
//! other end it stays down until the machine restarts.

use super::aic::Regs;
use super::ans_queue::{Queues, Rings};
use super::ans_regs::AnsPort;
use super::ans_start::{Ans, Ended, Phase, Step, Why, POWER_MS};
use super::asc_mailbox::AscRegs;
use super::coproc_memory_types::DmaFrames;

impl<P: AnsPort, M: AscRegs + Clone, S: Regs, F: DmaFrames> Ans<P, M, S, F> {
    /// Whether it is down with no memory kept and every read taken back.
    pub fn clean(&self) -> bool {
        let over = self.ended().is_some_and(|e| e.kept == 0 && !e.rings_kept);
        over && self.queues.out() == 0
    }

    /// Begin a new start with new rings. False, with nothing touched, when it
    /// is not `clean` or there is no memory for them.
    pub fn again(&mut self, now: u64) -> bool {
        if !self.clean() {
            return false;
        }
        let Some(pa) = Self::take_rings(&mut self.memory.frames) else { return false };
        self.rings = Some(pa);
        self.queues = Queues::new(Rings::at(pa));
        self.phase = Phase::Up(Step::Cpu);
        (self.due, self.turns, self.clock) = (now.saturating_add(POWER_MS), 0, now);
        (self.asked, self.woken, self.asleep) = (false, false, false);
        (self.enabled, self.ready) = (false, false);
        (self.session, self.namespace, self.stopped) = (None, None, None);
        self.ended = Ended { why: Why::Asked, kept: 0, rings_kept: false };
        true
    }
}
