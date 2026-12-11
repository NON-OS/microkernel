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

//! /proc files that are made from the view alone, as they ship
//! (made/proc): what each path names, the maps of a process, its descriptors
//! and their fdinfo, the mount table files, /proc/sys, and a process
//! stat, statm, status, cmdline, environ and limits, over the host doubles
//! for what those read behind a syscall (cpu, the peer read, the nice and
//! limit tables).

#[path = "../../../../../capsule_linux/src/linux/file/made/proc/fds/mod.rs"]
pub mod fds;
#[path = "../../../../../capsule_linux/src/linux/file/made/proc/maps.rs"]
pub mod maps;
#[path = "../../../../../capsule_linux/src/linux/file/made/proc/mounts/mod.rs"]
pub mod mounts;
#[path = "../../../../../capsule_linux/src/linux/file/made/proc/names/mod.rs"]
pub mod names;
#[path = "../../../../../capsule_linux/src/linux/file/made/proc/pid_files/mod.rs"]
pub mod pid_files;
#[path = "../../../../../capsule_linux/src/linux/file/made/proc/pid_status/mod.rs"]
pub mod pid_status;
#[path = "../../../../../capsule_linux/src/linux/file/made/proc/sysctl.rs"]
pub mod sysctl;
