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

//! The soak build (`nonos-driver-hda-soak`): a stream plays on past its
//! client's stop, the self-test feeding it (`selftest::feed_idle`), until
//! SOAK_MINUTES of stream time have played; then it stops as a client's stop
//! would. Its minute lines and closing totals are an hour's record of the
//! refill with nothing else in the way.

/// An hour, and five minutes for the boot and the self-tests before it.
pub const SOAK_MINUTES: u64 = 65;

/// Whether a client's stop is answered and left undone: the stream runs and
/// its hour is not up.
pub fn holds(running: bool, minutes: u64) -> bool {
    running && minutes < SOAK_MINUTES
}

/// Whether a stream still running has played its hour and is stopped now.
pub fn due(running: bool, minutes: u64) -> bool {
    running && minutes >= SOAK_MINUTES
}
