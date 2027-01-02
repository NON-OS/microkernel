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

//! How long the pump (dchid_pump.rs) waits for a command. The kernel may look
//! late, with the answer there in time and behind other packets: once the time
//! is over, a step to which anything came gives it more, for as long again and
//! no longer, so an MTP that never stops talking ends it too. Pure.

use super::dchid_pump::COMMAND_NS;

#[derive(Default)]
pub(super) struct Clock {
    from: u64,
    /// The first step past the time, where something came.
    late: Option<u64>,
}

impl Clock {
    pub(super) fn start(&mut self, now: u64) {
        *self = Clock { from: now, late: None };
    }

    /// Whether the time is over at `now`, in a step to which bytes `came` or
    /// none did.
    pub(super) fn over(&mut self, now: u64, came: bool) -> bool {
        if now.saturating_sub(self.from) < COMMAND_NS {
            return false;
        }
        let late = *self.late.get_or_insert(now);
        !came || now.saturating_sub(late) >= COMMAND_NS
    }
}
