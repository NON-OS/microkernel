# Stopping and continuing a child: the job-control call

Proposed. Nothing here is merged or built yet. The owner approved one
minimal call for shell job control, on condition that it passes the
zero-holes, TCB and verification review before it merges. The TCB review
approved the design subject to the changes it asked for, and those are
written in below. The zero-holes and verification reviews are still to come.

## What it is for

Ctrl-Z in the shell stops the program in the foreground, `fg` continues it in
the foreground, and `bg` continues it in the background. Today the kernel
cannot do any of this from userland:

- `MkKill` (`src/syscall/microkernel/kill.rs:26-58`) only ends a process. It
  takes INT, TERM and KILL and refuses everything else.
- `stop_process` and `resume_process` (`src/process/api.rs:72-82`) exist only
  inside the kernel.

The line editor already reports `Event::Suspend` for Ctrl-Z
(`userland/nonos_shell/src/edit/editor.rs`). Today the shell ignores it,
because it has nothing to call.

Children running under the Linux personality are out of scope. Their
supervisor gives them job control as it gives them end of input: the terminal
forwards the key, and capsule_linux delivers SIGTSTP and SIGCONT inside its
own personality. This call is for native children only.

## Why the existing kernel functions cannot be exposed as they are

`suspend_process` (`src/process/core/suspend.rs:35-80`) was written for a
single CPU, and it captures the target's registers at the moment it is called.
That is wrong in three ways on the SMP kernel we ship:

1. **The target is running on another CPU.** The function records the last
   interrupt-saved context as the context to resume from (lines 57-64). It
   then marks the target Stopped and takes it off the run queue. The other
   CPU keeps running the target until its next switch, which saves newer
   registers. `resume_process` then writes the older ones back over them
   (lines 135-141). The program resumes with its registers rewound: memory
   has moved on and the registers have not.
2. **No context was ever saved.** The fallback builds a context from a
   default stack pointer `0x7FFF_FFFF_FFF8` and instruction pointer
   `0x0000_4000_0000` (lines 82-90). Resuming from that context jumps to an
   address the process never chose.
3. **The target is asleep or blocked.** Stopping overwrites the Sleeping or
   Blocked state with Stopped, and resuming sets Ready (line 142). The
   process wakes from a sleep or a wait that never ended. `wake_process`
   (`src/process/scheduler/dispatch/wake.rs:26-56`) takes care never to wake
   a process falsely; this would bypass it.

The stop also covers only the one pid, not the other threads in its group.

So the call does not reuse these functions. Nothing calls them, either.

- `ProcessManager::pause_process` (`src/process/manager.rs:47-49`) has no
  caller.
- `stop_process`, `resume_process` and `resume_process_by_pid`
  (`src/process/api.rs:72-82`) have no caller.
- `resume_and_switch` (`src/process/core/suspend.rs:150`) has no caller.
- `suspend_process` and `core::resume_process` are reached only through
  those wrappers.

They are deleted in a commit of their own before `MkJob`, together with
`SUSPENDED_CONTEXTS` and `SuspendedContext` (`src/process/core/types.rs:65`).
`suspend.rs` keeps the interrupt-context and FPU helpers, which the switch
path uses.

## The design: a stop flag, honoured where the scheduler already switches

A stopped process keeps its scheduling state. Stopped is a separate flag on
the process control block, beside its state, never a value of the state
itself.

- **`stop`** sets the flag on every member of the target's thread group
  (`thread_group_id`, as `src/process/exit/teardown.rs:63` gathers them).
  For each member:
  - If it is Ready, it leaves the run queue.
  - If it is Running on another CPU, that CPU is sent the reschedule
    interrupt the scheduler already uses. At its next switch it saves the
    registers as at any preemption and does not pick the member again.
  - If it is Sleeping or Blocked, it stays that way. Its deadline and its
    wake generation are untouched.

  The call returns once no member is running on any CPU (`cpu_running`,
  `src/process/scheduler/selection/on_cpu_find.rs:35`). That way the caller
  knows the job really has stopped, and `MkWait` does not have to change.

  The caller sleeps between checks, as `MkWait` does (`sleep_until` and
  then `yield_now`). It never spins, and never waits with interrupts off.
  The wait is bounded by the target reaching its next preemption point,
  not by a tick: the reschedule interrupt takes effect only there. A long
  path in the kernel that cannot be preempted, such as a large usercopy
  with interrupts masked, holds the wait for as long as it runs. When the
  caller and the target share one CPU, the caller's sleep is what lets the
  target be switched out.

  A member that was running while the group was walked can create a thread
  before it is switched out, and that thread is not flagged. So once no
  member is running, the group is walked again, and again, until a walk
  flags no new member. This ends: a member that is off its CPU cannot
  create a thread, and after the first drain every flagged member is off
  its CPU.
- **Claiming** refuses a process whose flag is set. `claim`
  (`src/process/scheduler/selection/claim.rs:23-35`) is where every CPU,
  whatever path chose the process (`pick`, a hand-off, the fallback), turns
  Ready into Running, under the state lock. The check goes there, and
  `stop` sets the flag under the same lock. So a claim either happens
  before the stop, in which case the member is running and the stop waits
  for it to leave, or it sees the flag. There is no third case.
- **A wake** reaching a stopped process does what it does today: Sleeping
  becomes Ready and the deadline is removed. Because of the flag, it is not
  put on the run queue. The wake is not lost; it is held until the process
  continues.
- **`continue`** clears the flag on every member, then puts each member that
  is Ready back on the run queue. A member still asleep or blocked stays as
  it is, so no wait ends early.

  A wake that lands between clearing the flag and queueing could otherwise
  queue the member twice. To prevent that, `continue` holds the member's
  state lock across both steps: it clears the flag and, if the member is
  Ready, queues it, all under the one lock. `wake_process` changes the state
  under the same lock and queues only when the flag is clear, so exactly
  one of them queues the member.
- **Teardown** of a stopped process (`MkKill`) does not depend on the flag.
  `teardown` ends a process that is not running, and a stopped one is not
  running. It releases nothing the flag holds, because the flag holds
  nothing. A stopped process stays killable whatever its state: Ready,
  Sleeping with or without a passed deadline, or Blocked.
- **The parent exits.** Its children are handed to pid 1
  (`reparent_orphans`, `src/process/core/init.rs:40-44`, called from
  `src/process/exit/finalize.rs:53`). Pid 1 has no shell to continue them
  with, so a stopped child would stay stopped forever. Instead,
  `reparent_orphans` continues every stopped member as it re-parents it,
  under the same rule as `continue`, and the child runs on as any other
  orphan does today. Tearing it down with its parent is the other choice,
  but that would make a stopped child the only kind of child a parent's
  exit ends.

The flag is kept general so other callers can use it, as the workbench
design does for pause and resume:
- `set_stopped(pcb)` and `clear_stopped(pcb)` act on one control block,
  each under its state lock;
- `for_each_in_group(tgid, f)` is the walk.

`MkJob` is one caller of these, and the only one this change adds.

Registers are saved only where the kernel saves them today: at a switch.
Nothing is captured by the caller and nothing is written back, so the first
two failures above cannot happen. A sleep or block is never rewritten, so
the third cannot happen either.

## The call

One number, `MkJob` (tag `MJOB`), with two arguments:

| Argument | Meaning |
|---|---|
| `pid` | the child to act on. It must fit in u32 (`u32_arg`) or the call returns `ERRNO_INVAL` |
| `op` | `1` stop, `2` continue. Any other value returns `ERRNO_INVAL` |

It returns `0` on success, and also when the target is already in the state
asked for. A shell racing its own `fg` gets an answer, not an error.

**Who may call it.** Only the target's parent: `get_parent_pid(target) ==
caller`, the same baseline `MkKill` uses.

- No capability widens it. ProcessControl and Admin do not apply, because
  job control is a parent's business, not a supervisor's.
- A target that is a foreign guest's thread (`foreign::supervisor_of(target)`
  is set) gets `ERRNO_PERM`, so the personality stays the only authority
  over its guests.
- An ended target is treated as `MkKill` treats it, with the parent check
  first. A zombie is still the caller's child, and gets `0`. A child that
  has been reaped has no parent left, and gets `ERRNO_PERM`.

**The capability table.** It is gated as `MkKill` and `MkWait` are, by
`caps.can_ipc()` (`src/syscall/contract/cap_table/mk_ipc.rs:39-40`). No new
capability bit is added and no capsule's grant changes. A process that may
already end its child may also pause it.

**What it does not do.** It does not:

- deliver a signal;
- give a process a way to stop itself;
- notify the parent of a stop it did not ask for;
- create process groups or a controlling terminal.

The terminal knows which child is in the foreground because it started it.
It decides where keys go (`MkProcInput`), and that decision stays in
userland.

## What changes, file by file

In two commits. The first deletes the dead suspend path:

| File | Change |
|---|---|
| `src/process/core/suspend.rs` | delete `suspend_process`, `resume_process`, `resume_and_switch` and `SUSPENDED_CONTEXTS`; keep the interrupt-context and FPU helpers |
| `src/process/core/types.rs` | delete `SuspendedContext` |
| `src/process/api.rs`, `src/process/manager.rs`, `src/process/mod.rs` | delete `stop_process`, `resume_process`, `resume_process_by_pid`, `pause_process` and their re-exports |

The second adds the call:

| File | Change |
|---|---|
| `src/syscall/numbers/defs.rs`, `src/syscall/abi/registry/mk.rs` | the `MkJob` number and its registry row |
| `src/syscall/contract/cap_table/mk_ipc.rs` | `MkJob => caps.can_ipc()` |
| `src/syscall/dispatch/router/microkernel_ops/` | the route |
| `src/syscall/microkernel/job.rs` (new) | argument checks, the parent and foreign checks, then `process::job::{stop, cont}` |
| `src/process/job.rs` (new) | `set_stopped`, `clear_stopped`, `for_each_in_group`, the reschedule interrupt, the sleeping wait for no member running, and the re-walk until nothing new is flagged |
| process control block | `stopped: AtomicBool` |
| `src/process/scheduler/selection/claim.rs` | refuse to claim a stopped process, under the state lock |
| `src/process/scheduler/dispatch/wake.rs` | queue a woken member only when its flag is clear, under the state lock |
| `src/process/core/init.rs` | `reparent_orphans` continues a stopped orphan |
| `abi/` and `docs/abi/syscalls-numbers.md` | the number and its contract |
| userland (`nonos_shell`, capsule_terminal) | `Event::Suspend` calls stop on the foreground child; `jobs`, `fg` and `bg`. Built after the kernel side merges |

## Proofs asked for before merge

- **Kernel host tests** (`kernel_proofs`):
  - stop a Running, Ready, Sleeping and Blocked target, then continue each;
  - a wake that arrives while stopped is held, and runs after continue;
  - a deadline that passes while stopped;
  - stop and continue repeated in a loop;
  - a stopped target ended by `MkKill`, then reaped by `MkWait`;
  - a stopped member whose sleep deadline passes, then killed;
  - a parent exiting with a stopped child, which is continued under pid 1;
  - a member that creates a thread while the group is being stopped, where
    the new thread ends up stopped too;
  - a wake racing `continue`, where the member is queued once;
  - the caller and the target on one CPU;
  - a zombie target, which gets `0`, and a reaped one, which gets
    `ERRNO_PERM`;
  - a non-parent caller, a foreign guest thread, a bad `op`, and a pid
    wider than u32.
- **SMP stress under QEMU** with 2, 4 and 8 CPUs, as in the T13 boots: a
  child counting in a register-heavy loop is stopped and continued 10,000
  times while the count is checked. Rewound registers show up as a count
  going backwards.
- **Fuzz:** the dispatcher fuzz target gains `MkJob` with arbitrary `pid`
  and `op`.
- **Verification:**
  - a Kani harness: a stopped process is never claimed;
  - a Kani harness: continuing never makes a Sleeping or Blocked process
    Ready;
  - a Kani harness: a member that is Ready when continued is queued exactly
    once, whatever wake races the continue;
  - the cap-table extraction (`tools/extraction/regen.py --only cap_table`)
    regenerated and checked.
- **Zero holes:** no new capability, no widened check, and nothing reaches
  a process other than the caller's own native child.

## Settled in review

1. **Wait or return at once.** The call waits, sleeping between checks
   (TCB review). Its bound is given above.
2. **The unsafe suspend path.** It is deleted in a commit of its own,
   because nothing calls it (TCB review).
