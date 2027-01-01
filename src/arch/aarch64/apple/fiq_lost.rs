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

//! A FIQ with no source left raising it. The line is a level: a timer moved
//! on or a counter quieted while FIQs were masked can withdraw between the
//! signal and the read, and that FIQ is over once it returns. A source this
//! kernel cannot name raises it again at once, so only a run of them, with
//! no FIQ explained in between, says that one is there.

/// Unexplained FIQs in a row that are let go. A source that stays up comes
/// back on each return, so a run is past this long before the next tick.
pub const LOST_MAX: u32 = 64;

/// The run after one more FIQ, and whether it says a source is stuck.
pub const fn after(run: u32, explained: bool) -> (u32, bool) {
    if explained {
        return (0, false);
    }
    let run = run.saturating_add(1);
    (run, run > LOST_MAX)
}
