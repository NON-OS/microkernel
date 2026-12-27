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
//! What a rejoin pass, and a join it hands the driver, lead to.

use super::codes::step_for;
use super::{Machine, Phase, Step, JOIN_WATCH_MS, REJOIN_FIRST_MS, REJOIN_MAX_MS, WATCH_EVERY_MS};

impl Machine {
    pub(super) fn after_rejoin(&mut self, now_ms: i64, step: Step) {
        match step {
            Step::Answered { joined: true, .. } => self.joined(),
            Step::Started(index) => {
                let until_ms = now_ms.saturating_add(JOIN_WATCH_MS);
                self.phase = Phase::Joining { index, until_ms };
                self.next_ms = now_ms.saturating_add(WATCH_EVERY_MS);
            }
            Step::Refused(_) | Step::Done => self.give_up(),
            Step::NotYet
            | Step::NoCard
            | Step::NoneInRange
            | Step::Unread
            | Step::Answered { joined: false, .. } => self.back_off(now_ms),
        }
    }

    /// A rejoin pass that did not join for a reason that may pass: the next
    /// waits twice the wait before, up to `REJOIN_MAX_MS`.
    fn back_off(&mut self, now_ms: i64) {
        // A rejoin does not run out of passes: past the cap it tries every
        // `REJOIN_MAX_MS`, so a network back after an hour is joined all the
        // same.
        self.link.backoff_ms = self.link.backoff_ms.saturating_mul(2).min(REJOIN_MAX_MS);
        self.next_ms = now_ms.saturating_add(self.link.backoff_ms);
        // A network heard again brings no pass within the first wait of this
        // one.
        let first = now_ms.saturating_add(REJOIN_FIRST_MS);
        self.link.early_ms = self.link.early_ms.max(first);
    }

    /// A join the driver ran on came back with `code` (the link's history,
    /// newer than the join): in a rejoin, joined, refused (the rejoin ends),
    /// or a transient failure, which uses one attempt and backs off. Outside
    /// a rejoin the watch runs on. Returns the join that ended, and whether
    /// it joined.
    pub fn join_ended(&mut self, now_ms: i64, code: i32) -> Option<(u8, bool)> {
        let Phase::Joining { index, .. } = self.phase else { return None };
        if !self.rejoining() {
            return None;
        }
        self.phase = Phase::Waiting;
        self.after_rejoin(now_ms, step_for(index, code));
        Some((index, code == 0))
    }

    /// A join came up: autojoin is done and the link is watched from here.
    pub(super) fn joined(&mut self) {
        self.phase = Phase::Done;
        self.link.left = 0;
        self.link.up = true;
    }

    /// The rejoin ends without the link. Only a link seen up again, joined
    /// from Settings, starts another.
    pub(super) fn give_up(&mut self) {
        self.phase = Phase::Done;
        self.link.left = 0;
    }
}
