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

//! Why the Mesh refused.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshError {
    /// The packet did not come over the local link: its address is not
    /// link-local, or it crossed a router on its way.
    OffLink,
    /// The packet came from a machine other than the one the pairing
    /// began with.
    Other,
    /// A message out of its turn or of the wrong length, or one more
    /// after the pairing ended.
    Order,
    /// The other machine did not prove the code.
    Code,
    /// The key exchange was refused, or the randomness handed in was dead.
    Key,
    /// A sealed frame that does not open, or a carried image that is too
    /// long. Nothing after it is trusted.
    Damaged,
    /// The peer has no room for the backup.
    Full,
    /// The peer keeps no backup by that name.
    Absent,
    /// The backup the peer gave back is older than the turn asked for.
    Stale,
}
