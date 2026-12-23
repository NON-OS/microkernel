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

//! What a check can come to. Only `Proven` is drawn as a pass, and nothing
//! becomes `Proven` by default: every other state says why it is not.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Checked in this boot, and it held.
    Proven,
    /// Checked in this boot, and it did not hold.
    Failed,
    /// The check exists and did not run, or its result is not in yet.
    NotChecked,
    /// The check ran, and what it covers does not reach this claim.
    NotCovered,
    /// The kernel says so; nothing measured it. A fact, never a pass.
    Stated,
    /// The answer could not be read, so nothing is claimed either way.
    Unread,
}

impl State {
    pub const fn word(self) -> &'static str {
        match self {
            State::Proven => "Proven",
            State::Failed => "Failed",
            State::NotChecked => "Not checked",
            State::NotCovered => "Not covered",
            State::Stated => "Stated",
            State::Unread => "Not readable",
        }
    }
}
