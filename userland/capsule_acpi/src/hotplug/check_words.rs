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

//! A device check that ran out of time, in words a person reads, said after
//! the counted line (`look.rs`). Pure: the host proofs mount it.

/// "Looking again at the devices under ", the path, " stopped after ",
/// the seconds, " seconds with ", how many, " of ", how many, then `CUT_END`.
pub(crate) const CUT: [&[u8]; 4] =
    [b"Looking again at the devices under ", b" stopped after ", b" seconds with ", b" of "];
pub(crate) const CUT_END: &[u8] = b" looked at: the firmware was too slow to answer for them all, \
    and the others are left as they were until it asks again";

/// Whole seconds for the plain line, never fewer than were spent.
pub(crate) fn seconds(ms: u64) -> u64 {
    ms.div_ceil(1000)
}
