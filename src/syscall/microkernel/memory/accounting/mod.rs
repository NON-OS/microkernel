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

//! Per-process mmap accounting: per-pid byte counts, a system total and a
//! short event ring, recorded on map and unmap and dumped on OOM.

mod dump;
mod munmap_rule;
mod record_mmap;
mod record_munmap;
mod short;
mod short_rule;
mod state;

pub use dump::dump_mmap_accounting;
pub(super) use record_mmap::record_mmap;
pub(crate) use record_munmap::program_ended;
pub(super) use record_munmap::record_munmap;
pub(super) use short::refused as refused_short;
