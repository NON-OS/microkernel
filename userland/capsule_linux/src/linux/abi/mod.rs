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

//! The Linux contract a compiled binary was built against: its numbers, its
//! errnos, and the names it knows them by.

#[cfg(target_arch = "aarch64")]
pub mod arm64;
#[cfg(target_arch = "aarch64")]
pub mod arm64_frame;
pub mod errno;
pub mod errno_sock;
pub mod name;
pub mod nr;
pub mod nr_high;
pub mod nr_link;
pub mod nr_path;
pub mod nr_mem;
pub mod errno_io;
pub mod nr_file;
pub mod nr_sig;
pub mod nr_sched;
pub mod nr_sock;
pub mod regs;
