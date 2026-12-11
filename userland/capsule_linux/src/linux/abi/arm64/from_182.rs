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

//! The arm64 calls numbered 182 to 287, as their x86_64 numbers.

/// The x86_64 number of arm64 call `nr`, 182 to 287, or None.
pub(super) fn to_x86_64(nr: u64) -> Option<u64> {
    Some(match nr {
        182 => 242, // sys_mq_timedsend
        183 => 243, // sys_mq_timedreceive
        184 => 244, // sys_mq_notify
        185 => 245, // sys_mq_getsetattr
        186 => 68,  // sys_msgget
        187 => 71,  // sys_msgctl
        188 => 70,  // sys_msgrcv
        189 => 69,  // sys_msgsnd
        190 => 64,  // sys_semget
        191 => 66,  // sys_semctl
        192 => 220, // sys_semtimedop
        193 => 65,  // sys_semop
        194 => 29,  // sys_shmget
        195 => 31,  // sys_shmctl
        196 => 30,  // sys_shmat
        197 => 67,  // sys_shmdt
        198 => 41,  // sys_socket
        199 => 53,  // sys_socketpair
        200 => 49,  // sys_bind
        201 => 50,  // sys_listen
        202 => 43,  // sys_accept
        203 => 42,  // sys_connect
        204 => 51,  // sys_getsockname
        205 => 52,  // sys_getpeername
        206 => 44,  // sys_sendto
        207 => 45,  // sys_recvfrom
        208 => 54,  // sys_setsockopt
        209 => 55,  // sys_getsockopt
        210 => 48,  // sys_shutdown
        211 => 46,  // sys_sendmsg
        212 => 47,  // sys_recvmsg
        213 => 187, // sys_readahead
        214 => 12,  // sys_brk
        215 => 11,  // sys_munmap
        216 => 25,  // sys_mremap
        217 => 248, // sys_add_key
        218 => 249, // sys_request_key
        219 => 250, // sys_keyctl
        220 => 56,  // sys_clone
        221 => 59,  // sys_execve
        222 => 9,   // sys_mmap
        223 => 221, // sys_fadvise64
        224 => 167, // sys_swapon
        225 => 168, // sys_swapoff
        226 => 10,  // sys_mprotect
        227 => 26,  // sys_msync
        228 => 149, // sys_mlock
        229 => 150, // sys_munlock
        230 => 151, // sys_mlockall
        231 => 152, // sys_munlockall
        232 => 27,  // sys_mincore
        233 => 28,  // sys_madvise
        234 => 216, // sys_remap_file_pages
        235 => 237, // sys_mbind
        236 => 239, // sys_get_mempolicy
        237 => 238, // sys_set_mempolicy
        238 => 256, // sys_migrate_pages
        239 => 279, // sys_move_pages
        240 => 297, // sys_rt_tgsigqueueinfo
        241 => 298, // sys_perf_event_open
        242 => 288, // sys_accept4
        243 => 299, // sys_recvmmsg
        260 => 61,  // sys_wait4
        261 => 302, // sys_prlimit64
        262 => 300, // sys_fanotify_init
        263 => 301, // sys_fanotify_mark
        264 => 303, // sys_name_to_handle_at
        265 => 304, // sys_open_by_handle_at
        266 => 305, // sys_clock_adjtime
        267 => 306, // sys_syncfs
        268 => 308, // sys_setns
        269 => 307, // sys_sendmmsg
        270 => 310, // sys_process_vm_readv
        271 => 311, // sys_process_vm_writev
        272 => 312, // sys_kcmp
        273 => 313, // sys_finit_module
        274 => 314, // sys_sched_setattr
        275 => 315, // sys_sched_getattr
        276 => 316, // sys_renameat2
        277 => 317, // sys_seccomp
        278 => 318, // sys_getrandom
        279 => 319, // sys_memfd_create
        280 => 321, // sys_bpf
        281 => 322, // sys_execveat
        282 => 323, // sys_userfaultfd
        283 => 324, // sys_membarrier
        284 => 325, // sys_mlock2
        285 => 326, // sys_copy_file_range
        286 => 327, // sys_preadv2
        287 => 328, // sys_pwritev2
        _ => return None,
    })
}
