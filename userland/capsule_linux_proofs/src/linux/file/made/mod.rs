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

//! The parts of /proc the personality makes from the view it is lent, as
//! they ship (file/made): what a /proc path names, the maps of a process, its
//! descriptors and their fdinfo, the mount table files, and /proc/sys.
//! Left out are the files that read the kernel as they are made (stat,
//! statm, status, cmdline, environ, and the system-wide ones), and the
//! lending itself.

/* The boot id /proc/sys reads (boot_id.rs double). */
#[path = "host_boot_id.rs"]
pub mod boot_id;

pub mod exe;
pub mod proc;
/* A family from arbitrary bytes, and the line rules of /proc, for the proofs. */
pub mod proc_check;
/* The shape Linux gives a process stat, status, limits and the rest. */
pub mod proc_files_check;
#[cfg(test)]
mod proc_files_tests;
/* A family in any state a guest can bring it to, the doubles set to match. */
pub mod proc_state;
pub mod synth;
pub mod view;
