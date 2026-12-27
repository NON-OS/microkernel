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

//! What each pass leads to.

use super::state::bit;
use super::{
    Machine, Phase, Step, JOIN_WATCH_MS, NOT_YET_MS, REJOIN_FIRST_MS, REJOIN_MAX_MS, RESCAN_MS,
    REST_MAX_MS, WATCH_EVERY_MS,
};

impl Machine {
    pub fn after_attempt(&mut self, now_ms: i64, step: Step) {
        if self.rejoining() {
            return self.after_rejoin(now_ms, step);
        }
        if step == Step::NoCard {
            return self.no_card(now_ms);
        }
        self.no_card_ms = 0;
        let wait = match step {
            Step::NotYet | Step::NoCard => NOT_YET_MS,
            Step::Answered { joined: true, .. } => return self.joined(),
            // Every saved network was tried this round: one that failed for
            // a reason anyone on the air could cause is tried again, after
            // twice the wait of the round before, up to `REJOIN_MAX_MS`, for
            // as long as Wi-Fi is on. Only a list with nothing left but
            // networks refused for good, or none saved, ends the boot's join.
            Step::Done if self.tried & !self.refused == 0 => {
                self.phase = Phase::Done;
                return;
            }
            Step::Done => {
                self.rounds = self.rounds.saturating_add(1);
                self.tried = self.refused;
                REJOIN_FIRST_MS.saturating_mul(1 << self.rounds.min(15)).min(REJOIN_MAX_MS)
            }
            Step::Refused(index) => {
                self.tried |= bit(index);
                self.refused |= bit(index);
                NOT_YET_MS
            }
            Step::Answered { index, joined: false } => {
                self.tried |= bit(index);
                self.empty_passes = 0;
                NOT_YET_MS
            }
            Step::Started(index) => {
                self.tried |= bit(index);
                self.empty_passes = 0;
                self.phase = Phase::Joining { index, until_ms: now_ms + JOIN_WATCH_MS };
                WATCH_EVERY_MS
            }
            Step::NoneInRange | Step::Unread => self.rest(),
        };
        self.next_ms = now_ms + wait;
    }
}

impl Machine {
    /// A pass found nothing to join, or no list to join from: the next comes
    /// after `RESCAN_MS`, each later one twice the wait before, up to
    /// `REST_MAX_MS`, without end.
    fn rest(&mut self) -> i64 {
        self.empty_passes = self.empty_passes.saturating_add(1);
        let doubled = u32::from(self.empty_passes.saturating_sub(1)).min(15);
        RESCAN_MS.saturating_mul(1 << doubled).min(REST_MAX_MS)
    }

    /// Waiting out a rest: the saved networks are read again for the next
    /// pass rather than held between passes.
    pub fn resting(&self) -> bool {
        self.phase == Phase::Waiting && self.empty_passes > 0 && !self.rejoining()
    }

    /// True on the pass that makes the rests `EMPTY_PASSES_MAX` long: the
    /// plain line for nothing in range is said once, the passes go on.
    pub fn say_rest(&self) -> bool {
        self.empty_passes == super::EMPTY_PASSES_MAX
    }
}
