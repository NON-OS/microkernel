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

//! Process and IPC calls, and granting capabilities.

use crate::capabilities::CapabilityToken;
use crate::syscall::numbers::SyscallNumber;

pub(super) fn check(caps: &CapabilityToken, number: SyscallNumber) -> Option<bool> {
    Some(match number {
        /*
         * A capsule may always learn its own pid: MkProcStat already shows
         * every pid to any valid caller, and nothing else comes with it.
         */
        SyscallNumber::MkGetPid => caps.is_valid(),
        /*
         * A capsule may always read the arguments it was started with: they
         * are its own, it learns nothing about anything else, and it gains
         * no right by them.
         */
        SyscallNumber::MkArgs => caps.is_valid(),
        SyscallNumber::MkThreadSpawn => caps.can_ipc(),
        /*
         * A capsule may only move its own fs base; that mutates nothing
         * outside its own PCB, so a valid token is the whole requirement.
         */
        SyscallNumber::MkSetTls => caps.is_valid(),
        SyscallNumber::MkProcOutput => caps.can_ipc(),
        SyscallNumber::MkProcError => caps.can_ipc(),
        SyscallNumber::MkProcInput => caps.can_ipc(),
        SyscallNumber::MkStdinRead => caps.can_ipc(),
        SyscallNumber::MkWait => caps.can_ipc(),
        SyscallNumber::MkKill => caps.can_ipc(),
        /*
         * Stops or continues the native child of the caller only
         * (`job_decide`): no wider than MkKill, which may already end it.
         */
        SyscallNumber::MkJob => caps.can_ipc(),

        SyscallNumber::MkIpcCall
        | SyscallNumber::MkIpcRecv
        | SyscallNumber::MkIpcRecvFrom
        | SyscallNumber::MkIpcReply
        | SyscallNumber::MkIpcRecvReq
        | SyscallNumber::MkIpcReplyTo
        | SyscallNumber::MkIpcSend
        | SyscallNumber::MkIpcSendToPid
        | SyscallNumber::MkServiceLookup
        | SyscallNumber::MkThreadGroup
        | SyscallNumber::MkServiceRegister => caps.can_ipc(),
        /*
         * Grant: the handler asks for Admin again and refuses a bit the caller
         * lacks; the table asks first, so a capsule without Admin never
         * reaches it. Revoke: a process may drop its own bits without Admin,
         * so the table asks only for a valid token and the handler decides
         * (`grant_rule::revoke_decision`): Admin and init or the parent for
         * anyone else, init alone for a protected service.
         */
        SyscallNumber::MkCapGrant => caps.can_admin(),
        SyscallNumber::MkCapRevoke => caps.is_valid(),
        /*
         * The facts of a guest family, for the anonymity fronts deciding its
         * network grant: Network here, and the handler admits only the
         * processes registered as those fronts (family_fact/front.rs).
         */
        SyscallNumber::MkFamilyFact => caps.can_network(),
        /*
         * The label of a thread is set on itself alone and read under the rule in
         * thread_name.rs; it is a name for a person to read, so a valid
         * token is the whole requirement.
         */
        SyscallNumber::MkThreadName => caps.is_valid(),

        _ => return None,
    })
}
