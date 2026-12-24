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

//! What a signed consensus outside its window is said as. Every relay is
//! judged by the consensus, and the consensus by the clock, so a clock that
//! is not right leaves Tor off until it is; the words say which it is, as
//! far as this capsule can tell.

/// 2026-01-01 00:00 UTC in seconds: before this release was made, so a
/// clock reading earlier is wrong, whatever document it is held against.
pub const FLOOR_S: u64 = 1_767_225_600;

/// The line for a signed consensus refused at `now` (seconds) as outside
/// its window.
pub fn outside_window(now: u64) -> &'static [u8] {
    if now == 0 {
        b"the clock isn't set, so the Tor directory can't be checked; Tor waits for it"
    } else if now < FLOOR_S {
        b"the clock reads a time before this system was made, so the Tor directory \
can't be checked; Tor waits for it to be right"
    } else {
        b"the Tor directory is outside its time window: the clock is wrong, \
or the directory is out of date"
    }
}
