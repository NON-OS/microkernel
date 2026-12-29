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

//! That a message came, for the desktop's notices: a message received in a
//! chat that is not the open one, or in the open one while another window
//! holds the keyboard, raises one notice of fixed words, never its
//! text, its sender's name or the chat's. A burst gives one notice; the next
//! comes no sooner than QUIET_MS after it.

use super::state::Model;

/// The words of every notice, whoever wrote and whatever they wrote.
pub const NOTICE: &str = "a new SimpleX message";
/// The least time between two notices.
pub const QUIET_MS: i64 = 10_000;

impl Model {
    /// Whether to raise a notice at `now`: a message came unseen since the
    /// last one, and that one was QUIET_MS ago or more.
    pub fn take_notice(&mut self, now: i64) -> bool {
        let quiet = self.noticed_at.is_none_or(|at| now.saturating_sub(at) >= QUIET_MS);
        if !(self.unseen && quiet) {
            return false;
        }
        (self.unseen, self.noticed_at) = (false, Some(now));
        true
    }
}
