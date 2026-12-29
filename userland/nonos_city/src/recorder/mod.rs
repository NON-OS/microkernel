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
//! The flight recorder: a tape to stand in any moment of a log, the
//! playhead the time slider moves, and forks that let the user take a
//! moment and go on from there differently.

mod follow;
mod fork;
mod playhead;
mod scrub;
mod tape;

pub use follow::{follow, follow_due, FOLLOW_EVERY_MS};
pub use fork::{fork, fork_tape};
pub use playhead::{Bounds, Playhead, SPEEDS};
pub use scrub::Scrub;
pub use tape::{Tape, FIRST_EVERY, MAX_KEYS};
