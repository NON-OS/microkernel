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

//! Why a drive, or a piece of one, is refused.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// Not a package drive: the magic differs.
    Magic,
    /// Version field differs from the package drive format version.
    Version(u32),
    /// Role field names neither a package drive nor a model drive.
    Role(u32),
    /// Chunk byte count differs from the format chunk size.
    ChunkBytes(u32),
    /// Chunk count per group differs from the format group size.
    GroupChunks(u32),
    /// Domain bytes differ from the package drive domain.
    Domain,
    /// Reserved header bytes contain a nonzero value.
    Reserved,
    /// A region out of place: unaligned, overlapping, or past the drive.
    Geometry,
    /// A length that does not match what the header says.
    Length,
    /// Bytes whose BLAKE3 is not the one their parent names.
    Digest,
    /// An entry table that breaks a rule (table_check.rs says which).
    Table(&'static str),
    /// A chunk or group number past the drive last.
    Range,
    /// A signature over the header that is not that of the trust anchor.
    Signature,
    /// A serial below the floor the reader holds for this drive.
    Rollback,
    /// The device refused a read, or answered short.
    Device,
}
