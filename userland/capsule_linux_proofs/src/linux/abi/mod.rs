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

//! The errno table every call rule answers in, and the call numbers and
//! their names, each as it ships.

#[path = "../../../../capsule_linux/src/linux/abi/errno.rs"]
pub mod errno;
#[path = "../../../../capsule_linux/src/linux/abi/errno_io.rs"]
pub mod errno_io;
#[path = "../../../../capsule_linux/src/linux/abi/errno_sock.rs"]
pub mod errno_sock;
#[path = "../../../../capsule_linux/src/linux/abi/name.rs"]
pub mod name;
#[path = "../../../../capsule_linux/src/linux/abi/nr.rs"]
pub mod nr;
#[path = "../../../../capsule_linux/src/linux/abi/nr_file.rs"]
pub mod nr_file;
#[path = "../../../../capsule_linux/src/linux/abi/nr_high.rs"]
pub mod nr_high;
#[path = "../../../../capsule_linux/src/linux/abi/nr_link.rs"]
pub mod nr_link;
#[path = "../../../../capsule_linux/src/linux/abi/nr_mem.rs"]
pub mod nr_mem;
#[path = "../../../../capsule_linux/src/linux/abi/nr_path.rs"]
pub mod nr_path;
#[path = "../../../../capsule_linux/src/linux/abi/nr_sched.rs"]
pub mod nr_sched;
#[path = "../../../../capsule_linux/src/linux/abi/nr_sig.rs"]
pub mod nr_sig;
#[path = "../../../../capsule_linux/src/linux/abi/nr_sock.rs"]
pub mod nr_sock;
