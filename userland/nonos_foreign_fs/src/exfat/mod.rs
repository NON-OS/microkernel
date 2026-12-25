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

//! exFAT: the boot region with its checksum, the allocation table, the
//! entry sets of a directory with theirs, and file bytes, contiguous or
//! chained, read and written.

mod boot;
mod chain;
mod check;
mod dir;
mod entry;
mod path;
mod special;
mod sum;
mod upcase;
mod volume;
mod write;

pub use boot::Geometry;
pub use entry::Entry;
pub use volume::ExFat;
