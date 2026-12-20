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

//! exFAT, read: the boot region with its checksum, the allocation table,
//! the entry sets of a directory with theirs, and file bytes, contiguous or
//! chained. Writing is not here.

mod boot;
mod chain;
mod dir;
mod entry;
mod path;
mod sum;
mod volume;

pub use boot::Geometry;
pub use entry::Entry;
pub use volume::ExFat;
