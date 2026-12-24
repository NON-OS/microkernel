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

//! Whether the clock can judge a certificate at all, asked before the
//! ClientHello goes out. A chain is checked against the clock, and a clock
//! that was never set, or reads a time before this browser was made, cannot
//! tell a current certificate from one long past. Such a clock refuses the
//! fetch with words of its own; the page is fetched once the clock is right
//! (net.ntp sets it on Direct).

/// No certificate this browser accepts was checked before this time, as
/// `YYYYMMDDhhmmss`: 2026-01-01, before this release was made.
pub const FLOOR: u64 = 20260101000000;

/// Whether a certificate can be judged at `now`.
pub fn can_judge(now: u64) -> bool {
    now >= FLOOR
}
