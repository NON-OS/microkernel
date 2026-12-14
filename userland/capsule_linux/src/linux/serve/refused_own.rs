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
//! isolation model, and these would import the one of Linux: they are decisions, so
//! they are said as decisions and never read as forgotten. The calls Linux
//! itself no longer serves are in refused_gone.rs, and the ones of a feature
//! this kernel is built without in refused_absent.rs. Pure, so the host
//! proofs hold the errno of each.

use super::refused_absent::ABSENT;
use super::refused_gone::GONE;
use crate::linux::abi::errno;

const PERM: i64 = errno::EPERM;

const REFUSED: &[(u64, i64, &str)] = &[
    (101, PERM, "ptrace: a guest does not inspect or steer another"),
    (310, PERM, "process_vm_readv: no guest reads the memory of another"),
    (311, PERM, "process_vm_writev: no guest writes the memory of another"),
    (448, PERM, "process_mrelease: no guest reaps the memory of another"),
    (125, PERM, "capget: capabilities belong to the kernel, not to Linux"),
    (126, PERM, "capset: capabilities belong to the kernel, not to Linux"),
    (165, PERM, "mount: the tree is laid out by the personality"),
    (166, PERM, "umount2: the tree is laid out by the personality"),
    (161, PERM, "chroot: the family is already rooted at /linux"),
    (272, PERM, "unshare: namespaces belong to the personality"),
    (308, PERM, "setns: namespaces belong to the personality"),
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
    (275, errno::ENOSYS, "splice: a pipe copies and lends no pages; a guest reads and writes"),
    (276, errno::ENOSYS, "tee: a pipe copies and lends no pages; a guest reads and writes"),
    (278, errno::ENOSYS, "vmsplice: a pipe copies and lends no pages; a guest reads and writes"),
    (216, errno::ENOSYS, "remap_file_pages: deprecated by Linux; a guest maps the file again"),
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
    // Refused whole, where Linux reads the arguments first: a descriptor
    // that is not open is EBADF there, and open_tree that copies no tree
    // is a plain open. No guest holds what any of them acts on.
    (428, PERM, "open_tree: the tree is laid out by the personality"),
    (431, PERM, "fsconfig: the tree is laid out by the personality"),
    (442, PERM, "mount_setattr: the tree is laid out by the personality"),
    (443, PERM, "quotactl_fd: the store keeps its own budget"),
    (438, PERM, "pidfd_getfd: no guest takes the descriptors of another"),
];

/// The errno a call refused on purpose answers, and its name and reason;
/// None for a call that is served or was never decided.
pub fn decided(number: u64) -> Option<(i64, &'static str)> {
    let tables = [REFUSED, GONE, ABSENT];
    let mut rows = tables.iter().flat_map(|t| t.iter());
    rows.find(|(nr, _, _)| *nr == number).map(|&(_, code, why)| (code, why))
}
