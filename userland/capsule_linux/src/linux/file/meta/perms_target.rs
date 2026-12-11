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
//! What fchmodat2 changes and execveat runs, by the flags and whether the
//! name is empty.
//! Pure, so the host proofs hold it to the Linux order: an unknown flag is
//! EINVAL before the name is looked at.

pub const AT_SYMLINK_NOFOLLOW: u64 = 0x100;
pub const AT_EMPTY_PATH: u64 = 0x1000;

#[derive(Debug, PartialEq, Eq)]
pub enum Target {
    /// The name, through a final link or not.
    Named { follow: bool },
    /// The descriptor itself: an empty name with AT_EMPTY_PATH.
    Descriptor,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A flag outside the two: EINVAL.
    Invalid,
    /// An empty name without AT_EMPTY_PATH: ENOENT.
    Missing,
}

pub fn target(flags: u64, empty: bool) -> Result<Target, Refusal> {
    if flags & !(AT_SYMLINK_NOFOLLOW | AT_EMPTY_PATH) != 0 {
        return Err(Refusal::Invalid);
    }
    match (empty, flags & AT_EMPTY_PATH != 0) {
        (true, true) => Ok(Target::Descriptor),
        (true, false) => Err(Refusal::Missing),
        (false, _) => Ok(Target::Named { follow: flags & AT_SYMLINK_NOFOLLOW == 0 }),
    }
}
