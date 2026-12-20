# ADR 0019: threads as capability objects

**Status:** proposed, 2026-12-20. Design only: this record changes no code. It fixes the Thread object and five calls of the target surface, `KTHC`, `KTSU`, `KTRS`, `KTPR` and `KEXT`, before they land.

How to read it. A sentence about the tree as it stands cites the file and line it rests on. A sentence under a heading marked proposed describes code that does not exist.

## Context

The object model names a Thread with the rights `ReadRegs`, `WriteRegs`, `Resume`, `Suspend` and `SetPriority`, a thread made for a child under SpawnBroker, and one with a syscall-redirect endpoint under ForeignExec ([`docs/architecture/07-target-object-model.md:42-43`](../docs/architecture/07-target-object-model.md#L42-L43 "Thread"), [`:60`](../docs/architecture/07-target-object-model.md#L60 "Thread")). Processes, verdicts and the register calls of the foreign mechanism come with records of their own; this one fixes what a thread capability is and the calls on threads of a process the caller already runs in.

## What the code does today

1. **A thread is a pid in a thread group.** `MkThreadSpawn` starts one at an entry and a stack in the user half of the caller and returns its id ([`src/syscall/microkernel/process/thread.rs:20-30`](../src/syscall/microkernel/process/thread.rs#L20-L30 "sys_thread_spawn")), through `spawn_thread` ([`src/process/core/table/thread_spawn.rs:33`](../src/process/core/table/thread_spawn.rs#L33 "spawn_thread")).
2. **Exit ends one thread or the group** by a flag ([`src/syscall/microkernel/process.rs:39`](../src/syscall/microkernel/process.rs#L39 "sys_exit")).
3. **A process has five priorities**, idle to real time ([`src/process/core/types.rs:35-42`](../src/process/core/types.rs#L35-L42 "Priority")).
4. **The capability core already numbers the kind**: thread is kind 2 ([`src/capabilities/core/types.rs:29-31`](../src/capabilities/core/types.rs#L29-L31 "thread 2")).

## Decision (proposed)

1. **Kind and rights.** `KIND_THREAD` 2, made under class SpawnBroker for a child and under class IPC for a thread of the caller itself, as endpoints are. Rights: bit 0 `ReadRegs`, 1 `WriteRegs`, 2 `Resume`, 3 `Suspend`, 4 `SetPriority`. A copy takes a subset, as for every kind.
2. **`KTHC(p, entry, sp, tls) -> H`.** Until Process objects land, `p` must be 0, the process of the caller; any other value is EBADF. The new thread runs at once and its root capability, every right of the kind, goes in the lowest empty slot of the table of the caller, whose handle the call returns; a full table is ENOSPC and starts nothing. `entry` and `sp` are checked as `MkThreadSpawn` checks them; `tls` 0 sets none.
3. **`KTSU(t)` and `KTRS(t)`** need `Suspend` and `Resume`. A suspended thread runs no user code until resumed; a suspend of a suspended thread and a resume of a running one succeed and change nothing. A thread that suspends itself returns from the call only once resumed.
4. **`KTPR(t, band)`** needs `SetPriority`. `band` is 0 idle to 4 real time; a band above the priority of the calling thread is EPERM, so no thread raises another past itself.
5. **`KEXT(code)`** ends the process of the caller, every thread of it, as `MkExit` with the group flag does. A thread ends alone by returning to the exit path its C library or runtime gives it; the call that runs there is settled with the C library lane.
6. **A capability to an ended thread stays a capability.** Calls on it are ESRCH; the object is freed when no slot names it, as every object is.

## Why

Making a thread a capability lets a debugger, a supervisor or a runtime act on a thread it was given, not on any thread whose id it can guess, and gives the foreign mechanism one handle for the registers it reads and writes. Capping a priority at the caller keeps the rule of the object model, up to the maximum of the caller itself, without a policy table. Starting with the own process keeps the first unit inside what the kernel does today, so it can land before Process objects.

## Alternatives

- **A caller-chosen slot**, as `KNEW` takes. Rejected: the surface page returns a handle (`-> H`), and a runtime spawning threads has no slot plan; the lowest empty slot is deterministic and testable.
- **Ending one thread through `KEXT` with a flag**, as `MkExit` does today. Rejected: the surface page gives `KEXT` the process only, and a flag on the one call that never returns is an easy misuse.

## Limits

`KTRR`, `KTWR` and a named `yield_to` belong to the foreign mechanism and its record ([ADR 0002](0002-thread-redirect.md)). Kill, process creation and start, spawn limits and verdicts are the process family, not this record. A new call reaches files beyond the capability lane (ADR 0017, Limits).

## Check it yourself

```
python3 tools/doc_cite/doc_cite.py adr/0019-thread-objects.md
python3 tools/doc_style/doc_style.py adr/0019-thread-objects.md
```
