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

//! NTFS, read: the boot sector, MFT records with their update sequence,
//! attributes and their run lists, the `$I30` index of a directory, and
//! the unnamed data stream of a file. Compressed and encrypted streams and
//! attribute lists are refused by name; writing is not here.

mod attr;
mod boot;
mod data;
mod fixup;
mod index;
mod record;
mod runs;
mod volume;

pub use boot::Geometry;
pub use index::Entry;
pub use volume::Ntfs;
