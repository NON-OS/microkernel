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

//! What the shell does with what the store showed of the sealed list, and
//! what it remembers of a hand-over.

use nonos_lock::roots_wire::Handed;

use super::found::{Found, Why};
use super::seen::Seen;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step<'a> {
    /// The store has not settled: asked again the next round.
    Wait,
    /// The store gave no answer: asked again, later each time.
    Quiet,
    Hand(Handed<'a>),
    Withhold(Why),
}

pub fn step(found: &Found) -> Step<'_> {
    match found {
        Found::NotYet => Step::Wait,
        Found::NoAnswer => Step::Quiet,
        Found::Absent => Step::Hand(Handed::NoFile),
        Found::File(bytes) => Step::Hand(Handed::File(bytes)),
        Found::Refused(why) => Step::Withhold(*why),
    }
}

/// What a hand-over carries, kept for the check before the first write.
pub fn carried(handed: Handed<'_>) -> Seen {
    match handed {
        Handed::NoFile => Seen::Nothing,
        Handed::File(bytes) => Seen::List(bytes.to_vec()),
    }
}
