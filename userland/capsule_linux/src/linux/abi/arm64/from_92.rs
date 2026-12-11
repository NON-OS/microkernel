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

//! The arm64 calls numbered 92 to 181, as their x86_64 numbers.

/// The x86_64 number of arm64 call `nr`, 92 to 181, or None.
pub(super) fn to_x86_64(nr: u64) -> Option<u64> {
    Some(match nr {
        92 => 135,  // sys_personality
        93 => 60,   // sys_exit
        94 => 231,  // sys_exit_group
        95 => 247,  // sys_waitid
        96 => 218,  // sys_set_tid_address
        97 => 272,  // sys_unshare
        98 => 202,  // sys_futex
        99 => 273,  // sys_set_robust_list
        100 => 274, // sys_get_robust_list
        101 => 35,  // sys_nanosleep
        102 => 36,  // sys_getitimer
        103 => 38,  // sys_setitimer
        104 => 246, // sys_kexec_load
        105 => 175, // sys_init_module
        106 => 176, // sys_delete_module
        107 => 222, // sys_timer_create
        108 => 224, // sys_timer_gettime
        109 => 225, // sys_timer_getoverrun
        110 => 223, // sys_timer_settime
        111 => 226, // sys_timer_delete
        112 => 227, // sys_clock_settime
        113 => 228, // sys_clock_gettime
        114 => 229, // sys_clock_getres
        115 => 230, // sys_clock_nanosleep
        116 => 103, // sys_syslog
        117 => 101, // sys_ptrace
        118 => 142, // sys_sched_setparam
        119 => 144, // sys_sched_setscheduler
        120 => 145, // sys_sched_getscheduler
        121 => 143, // sys_sched_getparam
        122 => 203, // sys_sched_setaffinity
        123 => 204, // sys_sched_getaffinity
        124 => 24,  // sys_sched_yield
        125 => 146, // sys_sched_get_priority_max
        126 => 147, // sys_sched_get_priority_min
        127 => 148, // sys_sched_rr_get_interval
        128 => 219, // sys_restart_syscall
        129 => 62,  // sys_kill
        130 => 200, // sys_tkill
        131 => 234, // sys_tgkill
        132 => 131, // sys_sigaltstack
        133 => 130, // sys_rt_sigsuspend
        134 => 13,  // sys_rt_sigaction
        135 => 14,  // sys_rt_sigprocmask
        136 => 127, // sys_rt_sigpending
        137 => 128, // sys_rt_sigtimedwait
        138 => 129, // sys_rt_sigqueueinfo
        139 => 15,  // sys_rt_sigreturn
        140 => 141, // sys_setpriority
        141 => 140, // sys_getpriority
        142 => 169, // sys_reboot
        143 => 114, // sys_setregid
        144 => 106, // sys_setgid
        145 => 113, // sys_setreuid
        146 => 105, // sys_setuid
        147 => 117, // sys_setresuid
        148 => 118, // sys_getresuid
        149 => 119, // sys_setresgid
        150 => 120, // sys_getresgid
        151 => 122, // sys_setfsuid
        152 => 123, // sys_setfsgid
        153 => 100, // sys_times
        154 => 109, // sys_setpgid
        155 => 121, // sys_getpgid
        156 => 124, // sys_getsid
        157 => 112, // sys_setsid
        158 => 115, // sys_getgroups
        159 => 116, // sys_setgroups
        160 => 63,  // sys_newuname
        161 => 170, // sys_sethostname
        162 => 171, // sys_setdomainname
        163 => 97,  // sys_getrlimit
        164 => 160, // sys_setrlimit
        165 => 98,  // sys_getrusage
        166 => 95,  // sys_umask
        167 => 157, // sys_prctl
        168 => 309, // sys_getcpu
        169 => 96,  // sys_gettimeofday
        170 => 164, // sys_settimeofday
        171 => 159, // sys_adjtimex
        172 => 39,  // sys_getpid
        173 => 110, // sys_getppid
        174 => 102, // sys_getuid
        175 => 107, // sys_geteuid
        176 => 104, // sys_getgid
        177 => 108, // sys_getegid
        178 => 186, // sys_gettid
        179 => 99,  // sys_sysinfo
        180 => 240, // sys_mq_open
        181 => 241, // sys_mq_unlink
        _ => return None,
    })
}
