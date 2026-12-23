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

//! A boot with no Wi-Fi card: the passes back off, doubling to
//! `NO_CARD_MAX_MS`, and one runs as soon as a card's driver is seen.

use super::{Machine, Phase, NOT_YET_MS, NO_CARD_MAX_MS};

impl Machine {
    /// A pass found no Wi-Fi card at `now_ms`: wait twice as long as the
    /// last time, from `NOT_YET_MS` up to `NO_CARD_MAX_MS`.
    pub(super) fn no_card(&mut self, now_ms: i64) {
        self.no_card_ms = if self.no_card_ms == 0 {
            NOT_YET_MS
        } else {
            self.no_card_ms.saturating_mul(2).min(NO_CARD_MAX_MS)
        };
        self.next_ms = now_ms.saturating_add(self.no_card_ms);
    }

    /// Whether the machine is waiting out a pass that found no Wi-Fi card.
    pub fn waiting_for_card(&self) -> bool {
        self.phase == Phase::Waiting && self.no_card_ms != 0
    }

    /// A card's driver was seen at `now_ms`: the next pass is due now.
    pub fn card_seen(&mut self, now_ms: i64) {
        if self.waiting_for_card() {
            self.next_ms = self.next_ms.min(now_ms);
        }
    }

    /// True the first time it is asked, after a pass found no Wi-Fi card:
    /// the plain line is said once a boot.
    pub fn say_no_card(&mut self) -> bool {
        let first = self.no_card_ms != 0 && !self.no_card_said;
        self.no_card_said |= first;
        first
    }
}
