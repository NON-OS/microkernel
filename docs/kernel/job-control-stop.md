# Stopping and continuing a child: the job-control call

Proposed, for the zero-holes, TCB and verification review. Nothing here is
merged or built yet. The owner approved one minimal call for shell job
control, on condition that it passes that review before it merges.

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

So the call does not reuse these functions. They stay as they are, with their
one caller (`ProcessManager::pause_process`, `src/process/manager.rs:47-49`),
and the review should decide separately whether that caller is safe.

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
- **Teardown** of a stopped process (`MkKill`, or the parent's exit) does
  not depend on the flag. `teardown` ends a process that is not running, and
  a stopped one is not running. It releases nothing the flag holds, because
  the flag holds nothing.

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
- A target that has ended returns `0`, as `MkKill` does.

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

| File | Change |
|---|---|
| `src/syscall/numbers/defs.rs`, `src/syscall/abi/registry/mk.rs` | the `MkJob` number and its registry row |
| `src/syscall/contract/cap_table/mk_ipc.rs` | `MkJob => caps.can_ipc()` |
| `src/syscall/dispatch/router/microkernel_ops/` | the route |
| `src/syscall/microkernel/job.rs` (new) | argument checks, the parent and foreign checks, then `process::job::{stop, cont}` |
| `src/process/job.rs` (new) | the flag over the thread group, the reschedule interrupt, and the wait for no member running |
| process control block | `stopped: AtomicBool` |
| `src/process/scheduler/selection/claim.rs` | refuse to claim a stopped process, under the state lock |
| `src/process/scheduler/dispatch/run_queue.rs` | `add_to_run_queue` leaves a stopped process off the queue |
| `abi/` and `docs/abi/syscalls-numbers.md` | the number and its contract |
| userland (`nonos_shell`, capsule_terminal) | `Event::Suspend` calls stop on the foreground child; `jobs`, `fg` and `bg`. Built after the kernel side merges |

## Proofs asked for before merge

- **Kernel host tests** (`kernel_proofs`):
  - stop a Running, Ready, Sleeping and Blocked target, then continue each;
  - a wake that arrives while stopped is held, and runs after continue;
  - a deadline that passes while stopped;
  - stop and continue repeated in a loop;
  - a stopped target ended by `MkKill`;
  - a parent exiting with a stopped child;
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
  - the cap-table extraction (`tools/extraction/regen.py --only cap_table`)
    regenerated and checked.
- **Zero holes:** no new capability, no widened check, and nothing reaches
  a process other than the caller's own native child.

## Open questions for the review

1. Should the call wait until no member is running, or return at once and
   leave the shell to poll? The proposal waits. The wait is bounded by one
   scheduling tick per CPU.
2. `ProcessManager::pause_process` reaches the unsafe `suspend_process`.
   Should it move onto the flag in the same change, or in one of its own?
