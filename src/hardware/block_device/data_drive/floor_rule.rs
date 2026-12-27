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

//! What a read of the floor pair of a role leaves the drive check to go by.
//! A floor the TPM gave is held for the boot. A machine with no TPM, or whose
//! TPM holds no counter for the role (the loader could not define the pair),
//! is held at 0, as before. Any other failure holds nothing: the drive check
//! of that role waits, and the next pass reads the pair again.

/// What the TPM said when the pair of a role was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Read {
    /// The floor: how far the counter has risen above its base.
    Floor(u64),
    /// The TPM answered and holds no counter at the index of the role.
    NoPair,
    /// No TPM part was found on this machine.
    NoTpm,
    /// The read failed in any other way, or the pair is malformed.
    Failed,
}

/// The floor the drive check holds a header to, `None` while it is unknown.
pub(crate) const fn known(read: Read) -> Option<u64> {
    match read {
        Read::Floor(f) => Some(f),
        Read::NoPair | Read::NoTpm => Some(0),
        Read::Failed => None,
    }
}

/// Whether `read` is kept for the boot rather than asked again on the next
/// pass. A TPM that was not found is asked again, so one that answers later
/// is held to its floor.
pub(crate) const fn kept(read: Read) -> bool {
    matches!(read, Read::Floor(_) | Read::NoPair)
}
