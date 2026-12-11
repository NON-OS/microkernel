# Syscalls: IPC and services

Part of [Syscalls](syscalls.md).

### IPC and services

A message goes to an [endpoint](../overview/glossary-dma-pool.md#endpoint), a port a
service registered, and lands in the [inbox](../overview/glossary-hardware-broker.md#inbox) of
the process that serves it. See [IPC](ipc.md) for the arguments, the limits and
the ports.

| Tag | Number | Name | Capability | Gate | Meaning |
|---|---|---|---|---|---|
| `MISD` | `0x4453494D` | `MkIpcSend` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_ipc.rs:48` | Send a message to the endpoint a port number names. |
| `MIRC` | `0x4352494D` | `MkIpcRecv` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_ipc.rs:48` | Receive from the inbox of the caller (endpoint 0) or an endpoint it owns; a timeout of 0 waits for ever. |
| `MICL` | `0x4C43494D` | `MkIpcCall` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_ipc.rs:48` | Send a request and wait for the reply that carries its correlation token. |
| `MIRF` | `0x4652494D` | `MkIpcRecvFrom` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_ipc.rs:48` | Receive as `MIRC` does, and also write the pid of the sender. |
| `MIRY` | `0x5952494D` | `MkIpcReply` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_ipc.rs:48` | Answer a caller whose `MICL` this server took. |
| `MIRQ` | `0x5152494D` | `MkIpcRecvReq` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_ipc.rs:48` | Receive as `MIRF` does, and write the meta v1 of the request: sender, when queued, and the id `MIRT` answers it by. |
| `MIRT` | `0x5452494D` | `MkIpcReplyTo` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_ipc.rs:48` | Answer the request `MIRQ` named, and only that one; a second answer is `ENOENT`. |
| `MISP` | `0x5053494D` | `MkIpcSendToPid` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_ipc.rs:48` | Send straight to the `proc.<pid>` inbox of a process. |
| `MSVL` | `0x4C56534D` | `MkServiceLookup` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_ipc.rs:48` | Resolve a service name to its port and owning pid. |
| `MSVR` | `0x5256534D` | `MkServiceRegister` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_ipc.rs:48` | Register a service name on a port; few names may be claimed at run time. |

### Processes, memory and time

| Tag | Number | Name | Capability | Gate | Meaning |
|---|---|---|---|---|---|
| `MMAP` | `0x50414D4D` | `MkMmap` | Memory | `can_allocate_memory` `src/syscall/contract/cap_table/mk_proc.rs:38` | Map up to 2560 MiB of fresh zeroed pages, at a page-aligned address the caller names or one the kernel picks; returns the address. |
| `MUMP` | `0x504D554D` | `MkMunmap` | Memory | `can_deallocate_memory` `src/syscall/contract/cap_table/mk_proc.rs:39` | Unmap pages the caller mapped. |
| `MCLD` | `0x444C434D` | `MkCapsuleLoad` | CoreExec and IPC and Memory | `grants_all` `src/syscall/contract/cap_table/mk_proc.rs:41-44` | Verify a [capsule](../overview/glossary-boot-root-record.md#capsule) from the ELF, certificate, manifest and trailer the caller passes, and start it; returns the pid. |
| `MFRT` | `0x5452464D` | `MkFileRoot` | IPC | `grants` `src/syscall/contract/cap_table/mk_proc.rs` | The one tree `pid` may reach in the store: 0 for the whole store, else the length of the root with the root written to the buffer. Answered to the process itself and to the file service, which asks it for the sender of every request; `-EPERM` for anyone else, `-ESRCH` for a pid with no live process, which the file service refuses rather than reads as the whole store, `-ERANGE` when the root does not fit. |
| `MCVF` | `0x4656434D` | `MkCapsuleVerify` | CoreExec and IPC and Memory | `grants_all` `src/syscall/contract/cap_table/mk_proc.rs:46-49` | Run the same verification without starting anything, and write a summary. |
| `MCOF` | `0x464F434D` | `MkCapsOf` | SpawnBroker | `grants` `src/syscall/contract/cap_table/mk_proc.rs:47` | For a broker: whether the sender of a message it received, at the time of that message, holds SpawnWindow or AppInstall. 1 or 0; EINVAL for any other bit, ESRCH for a dead sender or a pid reused since (`src/syscall/microkernel/caps_of/rule.rs`). |
| `MEXT` | `0x5458454D` | `MkExit` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | End the calling thread with an exit code; the process ends when its first thread does. |
| `MEXG` | `0x4758454D` | `MkExitGroup` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | End the whole process of the calling thread with an exit code, from any of its threads. |
| `MPAL` | `0x4C41504D` | `MkPidAlive` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | 1 when a pid names a live process, else 0. |
| `MWAT` | `0x5441574D` | `MkWait` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_ipc.rs:35` | Wait, up to a timeout, for a child to exit, and return its exit code. |
| `MKIL` | `0x4C494B4D` | `MkKill` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_ipc.rs:36` | Send SIGINT, SIGTERM or SIGKILL to a child, a supervised guest, or, with ProcessControl or Admin, any process. |
| `MGPD` | `0x4450474D` | `MkGetPid` | valid token | `is_valid` `src/syscall/contract/cap_table/mk_ipc.rs:28` | the pid of the caller. |
| `MTGR` | `0x5247544D` | `MkThreadGroup` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_ipc.rs:52` | The process the thread of a pid belongs to, so a service can tell its own workers' messages; a thread of no other process answers its own pid. ENOENT for a pid that names no process. |
| `MKAR` | `0x52414B4D` | `MkArgs` | valid token | `is_valid` `src/syscall/contract/cap_table/mk_ipc.rs:34` | Copy the arguments of the caller, NUL separated. |
| `MTSP` | `0x5053544D` | `MkThreadSpawn` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_ipc.rs:26` | Start a thread in the address space of the caller; returns its id. |
| `MTRD` | `0x4452544D` | `MkThreadRedirect` | ThreadRedirect | `can_thread_redirect` `src/syscall/contract/cap_table/mk_device.rs` | Op 0 sets the thread handler of the process, op 1 sends one of its own threads there at its next timer return to user mode, op 2 returns the calling thread to where it was taken from ([ADR 0002](../../adr/0002-thread-redirect.md)). Served on x86_64 and aarch64, where SME state and TPIDR2_EL0 are held across the handler; riscv64 answers ENOSYS. |
| `MSTB` | `0x4254534D` | `MkSetTls` | valid token | `is_valid` `src/syscall/contract/cap_table/mk_ipc.rs:31` | Set the thread pointer base of the caller. |
| `MTNM` | `0x4D4E544D` | `MkThreadName` | valid token | `is_valid` `src/syscall/contract/cap_table/mk_ipc.rs:80` | Op 0 sets the label of the calling thread, up to 16 bytes of text cut at a whole character; op 1 copies the label of a thread out and returns its length, for its own process, its supervisor, or a holder of AttestRead or ProcessControl (any other caller is answered ESRCH). The label is for a person to read: nothing looks a process up by it. |
| `MYLD` | `0x444C594D` | `MkYield` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | Give up the CPU. |
| `MFTW` | `0x5754464D` | `MkFutexWait` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | Sleep while a 32-bit word holds an expected value. |
| `MFTK` | `0x4B54464D` | `MkFutexWake` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | Wake waiters on a word. |
| `MSPI` | `0x4950534D` | `MkSpawnInstance` | SpawnWindow | `can_spawn_window` `src/syscall/contract/cap_table/mk_surface.rs:37` | Ask for another window of an embedded, attested app. |
| `MTRN` | `0x4E52544D` | `MkToolRun` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_surface.rs:51` | Run a baked, attested tool by name as the child of the caller, holding no more than the caller unless the caller holds `SpawnWindow` (`src/userspace/tool_capsules/bound.rs`). |
| `MTMS` | `0x534D544D` | `MkTimeMillis` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | Wall-clock milliseconds; a time correction can move it. |
| `MMON` | `0x4E4F4D4D` | `MkTimeMonotonic` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | Milliseconds since boot; never moves backwards. |
| `MCPG` | `0x4750434D` | `MkClockPage` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | Where the caller sees the read-only clock page (`src/sys/clock/page/`), from which libc reads the `MkTimeMonotonic` clock without a syscall; `ENOSYS` when it is not mapped in the caller. |
| `MTRT` | `0x5452544D` | `MkTimeRtc` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | Read the real-time clock as a date and time record. |
| `MTAD` | `0x4441544D` | `MkTimeAdjust` | TimeSet | `can_set_time` `src/syscall/contract/cap_table/mk_proc.rs:36` | Correct the wall clock to a Unix time in milliseconds between 2025-01-01 and 2100-01-01 UTC. |
| `MBAT` | `0x5441424D` | `MkBatteryStatus` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | Battery charge, from the report of the ACPI capsule while it is under three minutes old, else `ENODEV` (no battery declared) or `EOPNOTSUPP`. `form` 0 answers the percentage; `form` 1 the whole word of the report (bits 0-7 charge, 0xFF unknown; 8 present; 9 charging; 10 discharging; 11 AC online; 12 AC known); any other form `EINVAL`. |

### Output, input and terminals

| Tag | Number | Name | Capability | Gate | Meaning |
|---|---|---|---|---|---|
| `MPST` | `0x5453504D` | `MkProcStat` | valid token | `is_valid` `src/syscall/contract/cap_table/mk.rs:54` | Read the process table; redacted unless the caller holds AttestRead or ProcessControl. |
| `MOUT` | `0x54554F4D` | `MkProcOutput` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_ipc.rs:32` | Drain one line a child wrote to its `stdout.<pid>` inbox. A line longer than the buffer is read in parts: the rest stays first in line for the next call. |
| `MERR` | `0x5252454D` | `MkProcError` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_ipc.rs:37` | Drain one line a child wrote to its `stderr.<pid>` inbox, which it has only when its parent piped its stderr apart (`MkProcSpawn` route bits 2-3 = 1). A line longer than the buffer is read in parts, as with `MkProcOutput`. A child that has exited keeps its stdout and stderr inboxes until its parent has read both dry. |
| `MPIN` | `0x4E49504D` | `MkProcInput` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_ipc.rs:33` | Feed one message to a child `stdin.<pid>` inbox. |
| `MSRD` | `0x4452534D` | `MkStdinRead` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_ipc.rs:34` | Read the stdin of the caller. |
| `MSOW` | `0x574F534D` | `MkStdoutWrite` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_device.rs:41` | Program stdout, to the `stdout.<pid>` inbox of the caller. |
| `MSEW` | `0x5745534D` | `MkStderrWrite` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_device.rs:47` | Program stderr, where the stderr route of the process sends it: by default on along its stdout route, as one stream; its own `stderr.<pid>` inbox, with the same `-EAGAIN` and `-EPIPE` as a piped stdout; the stderr of its parent; or nowhere. Returns the length taken. |
| `MPVW` | `0x5756504D` | `MkPrivateWrite` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_device.rs:41` | Output the launcher of only the caller reads, never the serial line. |
| `MTTY` | `0x5954544D` | `MkTtySet` | IPC | `can_ipc` `src/syscall/contract/cap_table/mk_surface.rs:50` | Say which of the streams of a child reach a terminal, and its size. |
| `MTTQ` | `0x5154544D` | `MkTtyQuery` | none | `true` `src/syscall/contract/cap_table/mk_surface.rs:51` | Ask whether stdin, stdout or stderr is on a terminal, and its size; else `ENOTTY`. |
| `MDBG` | `0x4742444D` | `MkDebug` | Debug | `can_debug` `src/syscall/contract/cap_table/mk_device.rs:40` | Write one diagnostic line of up to 256 bytes to the boot serial, and to the `stdout.<pid>` inbox of the caller. |
