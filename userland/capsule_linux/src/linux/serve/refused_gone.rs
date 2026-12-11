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

//! Calls Linux itself answers ENOSYS on x86_64: removed from it, reserved
//! and never served, or served to 32-bit programs alone. A guest is
//! answered what Linux answers, said as a decision (refused.rs).

use crate::linux::abi::errno;

pub(super) const GONE: &[(u64, i64, &str)] = &[
    (134, errno::ENOSYS, "uselib: removed from Linux"),
    (136, errno::ENOSYS, "ustat: removed from Linux"),
    (139, errno::ENOSYS, "sysfs: removed from Linux"),
    (156, errno::ENOSYS, "_sysctl: removed from Linux"),
    (174, errno::ENOSYS, "create_module: removed from Linux"),
    (177, errno::ENOSYS, "get_kernel_syms: removed from Linux"),
    (178, errno::ENOSYS, "query_module: removed from Linux"),
    (180, errno::ENOSYS, "nfsservctl: removed from Linux"),
    (181, errno::ENOSYS, "getpmsg: never served by Linux"),
    (182, errno::ENOSYS, "putpmsg: never served by Linux"),
    (183, errno::ENOSYS, "afs_syscall: never served by Linux"),
    (184, errno::ENOSYS, "tuxcall: never served by Linux"),
    (185, errno::ENOSYS, "security: never served by Linux"),
    (212, errno::ENOSYS, "lookup_dcookie: removed from Linux"),
    (214, errno::ENOSYS, "epoll_ctl_old: never served by Linux"),
    (215, errno::ENOSYS, "epoll_wait_old: never served by Linux"),
    (236, errno::ENOSYS, "vserver: never served by Linux"),
    (205, errno::ENOSYS, "set_thread_area: served by Linux to 32-bit programs alone"),
    (211, errno::ENOSYS, "get_thread_area: served by Linux to 32-bit programs alone"),
];
