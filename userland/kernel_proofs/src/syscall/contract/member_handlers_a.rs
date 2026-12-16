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

//! Each call on the member list and the file or files its handler is
//! written in, mapped by hand: what the dispatch arm calls, found by its `fn`
//! name. Split in two (member_handlers_b.rs) by length.

/// The first of the calls, each with its handler file or files.
pub(super) const HANDLERS_A: &[(&str, &[&str])] = &[
    ("CryptoRandom", &[include_str!("../../../../../src/syscall/dispatch/crypto/random.rs")]),
    ("MkIpcSend", &[include_str!("../../../../../src/syscall/microkernel/ipc/send.rs")]),
    ("MkIpcRecv", &[include_str!("../../../../../src/syscall/microkernel/ipc/recv.rs")]),
    (
        "MkIpcCall",
        &[include_str!("../../../../../src/syscall/microkernel/ipc/call/sys_ipc_call.rs")],
    ),
    ("MkIpcRecvFrom", &[include_str!("../../../../../src/syscall/microkernel/ipc/recv_from.rs")]),
    ("MkIpcReply", &[include_str!("../../../../../src/syscall/microkernel/ipc/reply.rs")]),
    (
        "MkIpcSendToPid",
        &[include_str!("../../../../../src/syscall/microkernel/ipc/send_to_pid.rs")],
    ),
    ("MkIpcRecvReq", &[include_str!("../../../../../src/syscall/microkernel/ipc/recv_req.rs")]),
    ("MkIpcReplyTo", &[include_str!("../../../../../src/syscall/microkernel/ipc/reply_to.rs")]),
    ("MkServiceLookup", &[include_str!("../../../../../src/syscall/microkernel/ipc/lookup.rs")]),
    (
        "MkThreadGroup",
        &[include_str!("../../../../../src/syscall/microkernel/ipc/thread_group.rs")],
    ),
    ("MkMmap", &[include_str!("../../../../../src/syscall/microkernel/memory/mmap.rs")]),
    ("MkMprotect", &[include_str!("../../../../../src/syscall/microkernel/memory/mprotect.rs")]),
    ("MkMunmap", &[include_str!("../../../../../src/syscall/microkernel/memory/munmap.rs")]),
    (
        "MkExit",
        &[
            include_str!("../../../../../src/syscall/microkernel/process.rs"),
            include_str!("../../../../../src/process/core/api.rs"),
        ],
    ),
    (
        "MkExitGroup",
        &[
            include_str!("../../../../../src/syscall/microkernel/process.rs"),
            include_str!("../../../../../src/process/exit/group_exit.rs"),
            include_str!("../../../../../src/process/exit/fault_group.rs"),
        ],
    ),
    ("MkPidAlive", &[include_str!("../../../../../src/syscall/microkernel/process/alive.rs")]),
    ("MkWait", &[include_str!("../../../../../src/syscall/microkernel/wait.rs")]),
    ("MkKill", &[include_str!("../../../../../src/syscall/microkernel/kill.rs")]),
    ("MkGetPid", &[include_str!("../../../../../src/syscall/microkernel/process.rs")]),
    ("MkArgs", &[include_str!("../../../../../src/syscall/microkernel/process/args.rs")]),
    ("MkThreadSpawn", &[include_str!("../../../../../src/syscall/microkernel/process/thread.rs")]),
    ("MkSetTls", &[include_str!("../../../../../src/syscall/microkernel/process/thread.rs")]),
    (
        "MkThreadName",
        &[include_str!("../../../../../src/syscall/microkernel/process/thread_name.rs")],
    ),
    (
        "MkThreadRedirect",
        &[
            include_str!("../../../../../src/process/redirect/call.rs"),
            include_str!("../../../../../src/process/redirect/state.rs"),
        ],
    ),
    ("MkYield", &[include_str!("../../../../../src/syscall/microkernel/process.rs")]),
    ("MkFutexWait", &[include_str!("../../../../../src/syscall/microkernel/futex/wait.rs")]),
    ("MkFutexWake", &[include_str!("../../../../../src/syscall/microkernel/futex/wake.rs")]),
    ("MkTimeMillis", &[include_str!("../../../../../src/syscall/microkernel/time/read.rs")]),
    ("MkTimeMonotonic", &[include_str!("../../../../../src/syscall/microkernel/time/read.rs")]),
    ("MkCpuTime", &[include_str!("../../../../../src/syscall/microkernel/time/cpu_time.rs")]),
    ("MkClockPage", &[include_str!("../../../../../src/syscall/microkernel/time/clock_page.rs")]),
    ("MkTimeRtc", &[include_str!("../../../../../src/syscall/microkernel/time/rtc.rs")]),
    ("MkProcStat", &[include_str!("../../../../../src/syscall/microkernel/procstat.rs")]),
    ("MkProcOutput", &[include_str!("../../../../../src/syscall/microkernel/proc_output.rs")]),
    ("MkProcInput", &[include_str!("../../../../../src/syscall/microkernel/proc_stdin.rs")]),
    ("MkStdinRead", &[include_str!("../../../../../src/syscall/microkernel/proc_stdin/read.rs")]),
    ("MkStdoutWrite", &[include_str!("../../../../../src/syscall/microkernel/stdout_write.rs")]),
    ("MkCapsOf", &[include_str!("../../../../../src/syscall/microkernel/caps_of/mod.rs")]),
    (
        "MkCapCheck",
        &[include_str!("../../../../../src/syscall/microkernel/capability/handlers.rs")],
    ),
    (
        "MkForeignSpawn",
        &[
            include_str!("../../../../../src/process/foreign_absent.rs"),
            include_str!("../../../../../src/process/foreign/spawn.rs"),
        ],
    ),
    (
        "MkForeignStart",
        &[
            include_str!("../../../../../src/process/foreign_absent.rs"),
            include_str!("../../../../../src/process/foreign/spawn_start.rs"),
        ],
    ),
    (
        "MkForeignWait",
        &[
            include_str!("../../../../../src/process/foreign_absent.rs"),
            include_str!("../../../../../src/process/foreign/wait.rs"),
        ],
    ),
    (
        "MkForeignReply",
        &[
            include_str!("../../../../../src/process/foreign_absent.rs"),
            include_str!("../../../../../src/process/foreign/trap_reply.rs"),
        ],
    ),
];
