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

//! Host doubles for the two things /proc reads that the capsule keeps
//! behind syscalls: a process measured use of the machine
//! (system/cpu/usage.rs, read from the kernel) and an open file
//! description shared offset (held/desc, a table the serve loop keeps).

/// system/cpu/usage.rs `Usage`, its fields alone.
pub mod cpu {
    #[derive(Clone, Copy, Default)]
    pub struct Usage {
        pub user: u64,
        pub system: u64,
        pub faults: u64,
        pub switches: u64,
        pub resident_kb: u64,
    }
}

/// held/desc with no description shared: the offset of every descriptor is its
/// own, which is what held/desc/offset.rs answers for one it holds none of.
pub mod desc {
    use crate::linux::guest::Fd;

    pub fn pos(fd: &Fd) -> u64 {
        fd.offset
    }

    pub fn of(_fd: &Fd) -> Option<u32> {
        None
    }
}
