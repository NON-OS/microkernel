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
// Written by tools/linux_abi/arm64_table.py from Linux v6.12
// scripts/syscall.tbl (arm64 64-bit ABIs) and arch/x86/entry/syscalls/syscall_64.tbl.
// Do not edit; run the tool.

//! The arm64 calls numbered 0 to 91, as their x86_64 numbers.

/// The x86_64 number of arm64 call `nr`, 0 to 91, or None.
pub(super) fn to_x86_64(nr: u64) -> Option<u64> {
    Some(match nr {
        0 => 206,  // sys_io_setup
        1 => 207,  // sys_io_destroy
        2 => 209,  // sys_io_submit
        3 => 210,  // sys_io_cancel
        4 => 208,  // sys_io_getevents
        5 => 188,  // sys_setxattr
        6 => 189,  // sys_lsetxattr
        7 => 190,  // sys_fsetxattr
        8 => 191,  // sys_getxattr
        9 => 192,  // sys_lgetxattr
        10 => 193, // sys_fgetxattr
        11 => 194, // sys_listxattr
        12 => 195, // sys_llistxattr
        13 => 196, // sys_flistxattr
        14 => 197, // sys_removexattr
        15 => 198, // sys_lremovexattr
        16 => 199, // sys_fremovexattr
        17 => 79,  // sys_getcwd
        19 => 290, // sys_eventfd2
        20 => 291, // sys_epoll_create1
        21 => 233, // sys_epoll_ctl
        22 => 281, // sys_epoll_pwait
        23 => 32,  // sys_dup
        24 => 292, // sys_dup3
        25 => 72,  // sys_fcntl
        26 => 294, // sys_inotify_init1
        27 => 254, // sys_inotify_add_watch
        28 => 255, // sys_inotify_rm_watch
        29 => 16,  // sys_ioctl
        30 => 251, // sys_ioprio_set
        31 => 252, // sys_ioprio_get
        32 => 73,  // sys_flock
        33 => 259, // sys_mknodat
        34 => 258, // sys_mkdirat
        35 => 263, // sys_unlinkat
        36 => 266, // sys_symlinkat
        37 => 265, // sys_linkat
        38 => 264, // sys_renameat
        39 => 166, // sys_umount
        40 => 165, // sys_mount
        41 => 155, // sys_pivot_root
        43 => 137, // sys_statfs
        44 => 138, // sys_fstatfs
        45 => 76,  // sys_truncate
        46 => 77,  // sys_ftruncate
        47 => 285, // sys_fallocate
        48 => 269, // sys_faccessat
        49 => 80,  // sys_chdir
        50 => 81,  // sys_fchdir
        51 => 161, // sys_chroot
        52 => 91,  // sys_fchmod
        53 => 268, // sys_fchmodat
        54 => 260, // sys_fchownat
        55 => 93,  // sys_fchown
        56 => 257, // sys_openat
        57 => 3,   // sys_close
        58 => 153, // sys_vhangup
        59 => 293, // sys_pipe2
        60 => 179, // sys_quotactl
        61 => 217, // sys_getdents64
        62 => 8,   // sys_lseek
        63 => 0,   // sys_read
        64 => 1,   // sys_write
        65 => 19,  // sys_readv
        66 => 20,  // sys_writev
        67 => 17,  // sys_pread64
        68 => 18,  // sys_pwrite64
        69 => 295, // sys_preadv
        70 => 296, // sys_pwritev
        71 => 40,  // sys_sendfile64
        72 => 270, // sys_pselect6
        73 => 271, // sys_ppoll
        74 => 289, // sys_signalfd4
        75 => 278, // sys_vmsplice
        76 => 275, // sys_splice
        77 => 276, // sys_tee
        78 => 267, // sys_readlinkat
        79 => 262, // sys_newfstatat
        80 => 5,   // sys_newfstat
        81 => 162, // sys_sync
        82 => 74,  // sys_fsync
        83 => 75,  // sys_fdatasync
        84 => 277, // sys_sync_file_range
        85 => 283, // sys_timerfd_create
        86 => 286, // sys_timerfd_settime
        87 => 287, // sys_timerfd_gettime
        88 => 280, // sys_utimensat
        89 => 163, // sys_acct
        90 => 125, // sys_capget
        91 => 126, // sys_capset
        _ => return None,
    })
}
