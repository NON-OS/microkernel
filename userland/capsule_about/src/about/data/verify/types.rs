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

//! What a check is, and what it can say.

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Verdict {
    /// Checked, and the claim survived.
    Holds,
    /// Checked, and it did not. This is the state that matters: the screen exists
    /// so that this can appear.
    Broken,
    /// Not established. The kernel did not answer, so nothing is claimed either
    /// way; an unanswered question must never render as a pass.
    Unknown,
}

impl Verdict {
    /// A settled yes-or-no.
    pub fn from_bool(ok: bool) -> Self {
        if ok {
            Verdict::Holds
        } else {
            Verdict::Broken
        }
    }
}

/// One rule tested against the live kernel, with the count that settled it.
pub struct Check {
    pub claim: &'static str,
    /// What it means when it did not hold.
    pub broken: &'static str,
    pub verdict: Verdict,
    /// How many processes matched what the rule forbids.
    pub found: u32,
}
