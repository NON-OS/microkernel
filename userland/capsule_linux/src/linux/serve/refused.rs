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

//! Calls refused on purpose, each with its reason. NONOS has its own
//! isolation model, and these would import those of Linux: they are decisions, so
//! they are said as decisions and never read as forgotten.

use crate::linux::abi::errno;

const PERM: i64 = errno::EPERM;

const REFUSED: &[(u64, i64, &str)] = &[
    (101, PERM, "ptrace: a guest does not inspect or steer another"),
    (310, PERM, "process_vm_readv: no guest reads another's memory"),
    (311, PERM, "process_vm_writev: no guest writes another's memory"),
    (125, PERM, "capget: capabilities are the kernel's, not Linux's"),
    (126, PERM, "capset: capabilities are the kernel's, not Linux's"),
    (165, PERM, "mount: the tree is laid out by the personality"),
    (166, PERM, "umount2: the tree is laid out by the personality"),
    (161, PERM, "chroot: the family is already rooted at /linux"),
    (272, PERM, "unshare: namespaces are the personality's"),
    (308, PERM, "setns: namespaces are the personality's"),
    (425, errno::ENOSYS, "io_uring_setup: a second call path around the gate"),
    (426, errno::ENOSYS, "io_uring_enter: a second call path around the gate"),
    (427, errno::ENOSYS, "io_uring_register: a second call path around the gate"),
    (253, errno::ENOSYS, "inotify_init: the store sends no change events to watch"),
    (294, errno::ENOSYS, "inotify_init1: the store sends no change events to watch"),
    (254, errno::ENOSYS, "inotify_add_watch: the store sends no change events to watch"),
    (255, errno::ENOSYS, "inotify_rm_watch: the store sends no change events to watch"),
    (206, errno::ENOSYS, "io_setup: a second call path around the gate"),
    (207, errno::ENOSYS, "io_destroy: a second call path around the gate"),
    (208, errno::ENOSYS, "io_getevents: a second call path around the gate"),
    (209, errno::ENOSYS, "io_submit: a second call path around the gate"),
    (210, errno::ENOSYS, "io_cancel: a second call path around the gate"),
    (333, errno::ENOSYS, "io_pgetevents: a second call path around the gate"),
    (248, errno::ENOSYS, "add_key: the keys of this machine are the keyring capsule"),
    (249, errno::ENOSYS, "request_key: the keys of this machine are the keyring capsule"),
    (250, errno::ENOSYS, "keyctl: the keys of this machine are the keyring capsule"),
    (444, errno::ENOSYS, "landlock_create_ruleset: the box confines the family"),
    (445, errno::ENOSYS, "landlock_add_rule: the box confines the family"),
    (446, errno::ENOSYS, "landlock_restrict_self: the box confines the family"),
    (154, errno::ENOSYS, "modify_ldt: no guest edits the segment tables"),
    (298, errno::ENOSYS, "perf_event_open: no guest counts what the processor does"),
    (300, errno::ENOSYS, "fanotify_init: the store sends no change events to watch"),
    (301, errno::ENOSYS, "fanotify_mark: the store sends no change events to watch"),
    (303, errno::ENOSYS, "name_to_handle_at: the store hands out no file handles"),
    (304, errno::ENOSYS, "open_by_handle_at: the store hands out no file handles"),
    (453, errno::ENOSYS, "map_shadow_stack: no guest is given a shadow stack"),
    // Privileged on Linux too: a program without the capability gets EPERM.
    (103, PERM, "syslog: no guest reads or clears the kernel log"),
    (153, PERM, "vhangup: the personality keeps the terminals"),
    (155, PERM, "pivot_root: the tree is laid out by the personality"),
    (163, PERM, "acct: no guest keeps process accounting"),
    (164, PERM, "settimeofday: the clock is set by the kernel alone"),
    (167, PERM, "swapon: the kernel alone pages memory"),
    (168, PERM, "swapoff: the kernel alone pages memory"),
    (169, PERM, "reboot: only the person restarts the machine"),
    (170, PERM, "sethostname: the machine names itself"),
    (171, PERM, "setdomainname: the machine names itself"),
    (172, PERM, "iopl: no guest reaches I/O ports"),
    (173, PERM, "ioperm: no guest reaches I/O ports"),
    (175, PERM, "init_module: no guest loads code into the kernel"),
    (176, PERM, "delete_module: no guest loads code into the kernel"),
    (179, PERM, "quotactl: the store keeps its own budget"),
    (227, PERM, "clock_settime: the clock is set by the kernel alone"),
    (246, PERM, "kexec_load: no guest replaces the kernel"),
    (313, PERM, "finit_module: no guest loads code into the kernel"),
    (320, PERM, "kexec_file_load: no guest replaces the kernel"),
    (429, PERM, "move_mount: the tree is laid out by the personality"),
    (430, PERM, "fsopen: the tree is laid out by the personality"),
    (432, PERM, "fsmount: the tree is laid out by the personality"),
    (433, PERM, "fspick: the tree is laid out by the personality"),
    (321, PERM, "bpf: no guest loads code into the kernel"),
    (323, PERM, "userfaultfd: no guest serves the page faults of memory"),
    // Gone from Linux itself, which answers ENOSYS for each.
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
];

/// The errno for a call refused on purpose, after saying why; None otherwise.
pub fn refused(number: u64) -> Option<u64> {
    let (_, code, why) = REFUSED.iter().find(|(nr, _, _)| *nr == number)?;
    let name = why.split(':').next().unwrap_or(why);
    crate::linux::boxed::note(crate::linux::boxed::Kind::Barred, name.as_bytes());
    let line = alloc::format!("[LINUX] refused {why}\n");
    let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
    Some(errno::fail(*code))
}
