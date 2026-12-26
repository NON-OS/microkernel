/-
NONOS Operating System
Copyright (C) 2026 NONOS Contributors

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version. See <https://www.gnu.org/licenses/>.

The first part of the table of the microkernel router, on the extracted code of
`src/syscall/dispatch/router/microkernel_ops/ops1.rs`.

`dispatch_fn` sends a call to `microkernel_ops::handle` when
`microkernel_ops::matches` holds, and that is `ops1::matches` or one of the
other three parts. The theorem below says `ops1::matches` holds of exactly the
50 numbers it lists, IPC, memory, process, time and attestation, and of
no other syscall number, and never fails.
-/

import NonosExtraction.ModSyscallDispatchRouterMicrokernelOpsOps1.Funs

open Aeneas Aeneas.Std Result
open nonos_m_syscall_dispatch_router_microkernel_ops_ops1

set_option linter.hashCommand false
set_option maxRecDepth 100000

namespace NonosExtraction.RouterOps1

/-- The numbers part 1 of the microkernel router claims, in its source order. -/
def Part1 : List syscall.numbers.defs.SyscallNumber := [
    syscall.numbers.defs.SyscallNumber.MkIpcSend,
    syscall.numbers.defs.SyscallNumber.MkIpcRecv,
    syscall.numbers.defs.SyscallNumber.MkIpcCall,
    syscall.numbers.defs.SyscallNumber.MkIpcRecvFrom,
    syscall.numbers.defs.SyscallNumber.MkIpcReply,
    syscall.numbers.defs.SyscallNumber.MkIpcRecvReq,
    syscall.numbers.defs.SyscallNumber.MkIpcReplyTo,
    syscall.numbers.defs.SyscallNumber.MkIpcSendToPid,
    syscall.numbers.defs.SyscallNumber.MkServiceLookup,
    syscall.numbers.defs.SyscallNumber.MkThreadGroup,
    syscall.numbers.defs.SyscallNumber.MkServiceRegister,
    syscall.numbers.defs.SyscallNumber.MkMmap,
    syscall.numbers.defs.SyscallNumber.MkMunmap,
    syscall.numbers.defs.SyscallNumber.MkMprotect,
    syscall.numbers.defs.SyscallNumber.MkCapsuleLoad,
    syscall.numbers.defs.SyscallNumber.MkCapsuleVerify,
    syscall.numbers.defs.SyscallNumber.MkProcSpawn,
    syscall.numbers.defs.SyscallNumber.MkFileRoot,
    syscall.numbers.defs.SyscallNumber.MkExit,
    syscall.numbers.defs.SyscallNumber.MkExitGroup,
    syscall.numbers.defs.SyscallNumber.MkPidAlive,
    syscall.numbers.defs.SyscallNumber.MkWait,
    syscall.numbers.defs.SyscallNumber.MkKill,
    syscall.numbers.defs.SyscallNumber.MkJob,
    syscall.numbers.defs.SyscallNumber.MkGetPid,
    syscall.numbers.defs.SyscallNumber.MkArgs,
    syscall.numbers.defs.SyscallNumber.MkThreadSpawn,
    syscall.numbers.defs.SyscallNumber.MkThreadName,
    syscall.numbers.defs.SyscallNumber.MkSetTls,
    syscall.numbers.defs.SyscallNumber.MkYield,
    syscall.numbers.defs.SyscallNumber.MkTimeMillis,
    syscall.numbers.defs.SyscallNumber.MkTimeMonotonic,
    syscall.numbers.defs.SyscallNumber.MkCpuTime,
    syscall.numbers.defs.SyscallNumber.MkToolchainList,
    syscall.numbers.defs.SyscallNumber.MkToolchainRead,
    syscall.numbers.defs.SyscallNumber.MkClockPage,
    syscall.numbers.defs.SyscallNumber.MkTimeRtc,
    syscall.numbers.defs.SyscallNumber.MkTimeAdjust,
    syscall.numbers.defs.SyscallNumber.MkBatteryStatus,
    syscall.numbers.defs.SyscallNumber.MkProcStat,
    syscall.numbers.defs.SyscallNumber.MkFutexWait,
    syscall.numbers.defs.SyscallNumber.MkFutexWake,
    syscall.numbers.defs.SyscallNumber.MkProcOutput,
    syscall.numbers.defs.SyscallNumber.MkProcError,
    syscall.numbers.defs.SyscallNumber.MkProcInput,
    syscall.numbers.defs.SyscallNumber.MkStdinRead,
    syscall.numbers.defs.SyscallNumber.MkAttestStatus,
    syscall.numbers.defs.SyscallNumber.MkAttestDoc,
    syscall.numbers.defs.SyscallNumber.MkAttestEntries,
    syscall.numbers.defs.SyscallNumber.MkLogTail,
    syscall.numbers.defs.SyscallNumber.MkBootCensus,
    syscall.numbers.defs.SyscallNumber.MkTpmVendor,
    syscall.numbers.defs.SyscallNumber.MkSendConsentAsk,
    syscall.numbers.defs.SyscallNumber.MkSendConsentRedeem,
    syscall.numbers.defs.SyscallNumber.MkSendConsentTake,
    syscall.numbers.defs.SyscallNumber.MkBootFacts]

theorem matches_is_exactly_part1 (nr : syscall.numbers.defs.SyscallNumber) :
    ∃ b, syscall.dispatch.router.microkernel_ops.ops1.matches nr = ok b ∧
      (b = true ↔ nr ∈ Part1) := by
  cases nr <;> simp [syscall.dispatch.router.microkernel_ops.ops1.matches, Part1]

#print axioms NonosExtraction.RouterOps1.matches_is_exactly_part1

end NonosExtraction.RouterOps1
