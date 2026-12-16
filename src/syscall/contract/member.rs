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

//! The system calls a developer workbench member may make.
//!
//! A member is refused every call this list does not name, before its
//! capabilities are looked at. The list names calls, so the default for a
//! call nobody has looked at, a new one included, is refusal; widening it is
//! an edit here and to the test that writes the list out
//! (kernel_proofs `member_tests`), so it is seen in review.
//!
//! The rule: what the ceiling of a member (CoreExec, IPC, Memory, ForeignExec) is
//! for, and nothing the kernel answers by asking a shared service process on
//! the behalf of the caller. The crypto calls go to crypto_pool, one process every
//! caller shares, so a member does its cryptography in its own address space
//! and takes only randomness, which the generator of the kernel serves. Left
//! out on purpose: registering a service name, the controls of the terminal,
//! pinning the pages of another process (to be held to the same workbench first),
//! the network (a grant), the display and input (a window comes with the
//! compositor mark), and everything the person or the install role owns.
//! The real needs of the workbench personality are measured when it lands.
//!
//! No call here is answered by a capsule on the behalf of the caller. One that
//! is, and that carries a path, a key name or a device, may join only once
//! the service it reaches checks the caller label itself (vfs has the
//! the pid of caller for this); otherwise it serves a member as a deputy.

use crate::syscall::numbers::SyscallNumber as N;

pub(crate) const fn member_may_call(n: N) -> bool {
    matches!(
        n,
        // Randomness, from the generator of the kernel.
        N::CryptoRandom
            // Messages, held to the workbench and its allowlist by the send path.
            | N::MkIpcSend
            | N::MkIpcRecv
            | N::MkIpcCall
            | N::MkIpcRecvFrom
            | N::MkIpcReply
            | N::MkIpcSendToPid
            | N::MkIpcRecvReq
            | N::MkIpcReplyTo
            | N::MkServiceLookup
            | N::MkThreadGroup
            // Its own process, memory, threads, children and time.
            | N::MkMmap
            | N::MkMunmap
            | N::MkMprotect
            | N::MkExit
            | N::MkExitGroup
            | N::MkPidAlive
            | N::MkWait
            | N::MkKill
            | N::MkGetPid
            | N::MkArgs
            | N::MkThreadSpawn
            | N::MkSetTls
            | N::MkThreadName
            | N::MkYield
            | N::MkFutexWait
            | N::MkFutexWake
            | N::MkTimeMillis
            | N::MkTimeMonotonic
            | N::MkCpuTime
            | N::MkClockPage
            | N::MkTimeRtc
            | N::MkProcStat
            | N::MkProcOutput
            | N::MkProcInput
            | N::MkStdinRead
            | N::MkStdoutWrite
            | N::MkCapsOf
            | N::MkCapCheck
            // The Linux personality: what ForeignExec is for.
            | N::MkForeignSpawn
            | N::MkForeignStart
            | N::MkForeignWait
            | N::MkForeignReply
            | N::MkForeignContext
            | N::MkForeignSignal
            | N::MkForeignInterrupt
            | N::MkThreadRedirect
            | N::MkPeerMap
            | N::MkPeerCopy
            | N::MkPeerProtect
            | N::MkPeerReadRows
            | N::MkPeerUnpin
            | N::MkForeignThread
            | N::MkPeerTls
            | N::MkForeignFork
            | N::MkPeerUnmap
            | N::MkForeignExec
            | N::MkServeOne
    )
}
