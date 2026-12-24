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

//! When the lids are read and what the kernel is told, apart from _LID and
//! the kernel call, so the rule can be held on a host.

/// Often enough for a lock that follows the lid; _LID is one EC read.
pub const LID_POLL_MS: u64 = 2_000;

/// Whether a reading is due at `now`: there is a lid, and its time came.
pub const fn due(lids: bool, now: u64, next_ms: u64) -> bool {
    lids && now >= next_ms
}

/// When the reading after one at `now` is due.
pub const fn next(now: u64) -> u64 {
    now.saturating_add(LID_POLL_MS)
}

/// The lids' state from each one's reading: open if any reads open,
/// closed if every one that could be read reads closed, None if none could.
pub fn combined(readings: impl IntoIterator<Item = Option<bool>>) -> Option<bool> {
    readings.into_iter().flatten().reduce(|a, b| a || b)
}

/// What to tell the kernel, which has `told`: the state read, if it is one
/// the kernel does not have.
pub fn tell(told: Option<bool>, read: Option<bool>) -> Option<bool> {
    read.filter(|&o| told != Some(o))
}

/// Said once while no lid can be read, so a person knows the lid's state is
/// not known; the lids are read again at every poll as before.
pub const UNREAD: &[u8] = b"Lid: the firmware does not say whether it is open, so closing it may not lock or blank the screen until it does";

/// Said once a lid is read again after `UNREAD` was said.
pub const AGAIN: &[u8] = b"Lid: the firmware says again whether it is open";

/// Whether to say `UNREAD` now: there is a lid, none could be read, and it
/// has not been said since a lid was last read.
pub const fn say_unread(lids: bool, read: Option<bool>, said: bool) -> bool {
    lids && read.is_none() && !said
}

/// Whether to say `AGAIN` now: `UNREAD` was said and a lid reads again.
pub const fn say_again(read: Option<bool>, said: bool) -> bool {
    read.is_some() && said
}
