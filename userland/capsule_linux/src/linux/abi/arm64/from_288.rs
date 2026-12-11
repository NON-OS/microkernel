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

//! The arm64 calls numbered 288 and up, as their x86_64 numbers.

/// The x86_64 number of arm64 call `nr`, 288 and up, or None.
pub(super) fn to_x86_64(nr: u64) -> Option<u64> {
    Some(match nr {
        288 => 329, // sys_pkey_mprotect
        289 => 330, // sys_pkey_alloc
        290 => 331, // sys_pkey_free
        291 => 332, // sys_statx
        292 => 333, // sys_io_pgetevents
        293 => 334, // sys_rseq
        294 => 320, // sys_kexec_file_load
        424 => 424, // sys_pidfd_send_signal
        425 => 425, // sys_io_uring_setup
        426 => 426, // sys_io_uring_enter
        427 => 427, // sys_io_uring_register
        428 => 428, // sys_open_tree
        429 => 429, // sys_move_mount
        430 => 430, // sys_fsopen
        431 => 431, // sys_fsconfig
        432 => 432, // sys_fsmount
        433 => 433, // sys_fspick
        434 => 434, // sys_pidfd_open
        435 => 435, // sys_clone3
        436 => 436, // sys_close_range
        437 => 437, // sys_openat2
        438 => 438, // sys_pidfd_getfd
        439 => 439, // sys_faccessat2
        440 => 440, // sys_process_madvise
        441 => 441, // sys_epoll_pwait2
        442 => 442, // sys_mount_setattr
        443 => 443, // sys_quotactl_fd
        444 => 444, // sys_landlock_create_ruleset
        445 => 445, // sys_landlock_add_rule
        446 => 446, // sys_landlock_restrict_self
        447 => 447, // sys_memfd_secret
        448 => 448, // sys_process_mrelease
        449 => 449, // sys_futex_waitv
        450 => 450, // sys_set_mempolicy_home_node
        451 => 451, // sys_cachestat
        452 => 452, // sys_fchmodat2
        453 => 453, // sys_map_shadow_stack
        454 => 454, // sys_futex_wake
        455 => 455, // sys_futex_wait
        456 => 456, // sys_futex_requeue
        457 => 457, // sys_statmount
        458 => 458, // sys_listmount
        459 => 459, // sys_lsm_get_self_attr
        460 => 460, // sys_lsm_set_self_attr
        461 => 461, // sys_lsm_list_modules
        462 => 462, // sys_mseal
        _ => return None,
    })
}
