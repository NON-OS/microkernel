# Stopping and continuing a child: the job-control call

Proposed. Nothing here is merged or built yet. The owner approved one
minimal call for shell job control, on condition that it passes the
zero-holes, TCB and verification review before it merges. The TCB review
approved the design subject to the changes it asked for. The verification
review returned "changes needed" with four fixes, then approved them. Both sets are written in
below; where they overlap, the stricter one is taken. The zero-holes
review is still to come.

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
single CPU, and it captures the registers of the target at the moment it is called.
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

- **`stop`** sets the flag on every member of the target thread group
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
  When the caller and the target share one CPU, the sleep of the caller is what
  lets the target be switched out.

  The wait has a hard limit. The target leaves its CPU at its next
  preemption point, which is where the reschedule interrupt
  (`send_reschedule_ipi`, `src/smp/ipi_handler.rs:23`) takes effect. A long
  kernel path that cannot be preempted, such as a large usercopy with
  interrupts masked, delays that point, and an interrupt can be lost.
  - Each time the caller wakes to check, it sends the interrupt again to
    every CPU still running a member.
  - If a member is still running at the limit (`JOB_STOP_WAIT_MS`, 100 ms
    proposed), the call returns `ERRNO_AGAIN` and leaves the flag set.
  - Leaving the flag set means no member is claimed again. The one still
    running leaves at its next switch, and calling stop again finishes
    the wait.

  A thread created during a stop must not escape it, which needs two
  things:
  - **Inheritance.** `spawn_thread_in` and `spawn_thread_parked`
    (`src/process/core/table/thread_spawn.rs:37-44`) copy the creating
    the flag of the thread into the new thread under the state lock of the creator,
    before the new thread can be queued. A thread made by a flagged
    creator is born stopped.
  - **The re-walk.** A creator that was not yet flagged when it made the
    thread hands on a clear flag. So once no member is running, the group
    is walked again, and again, until a walk flags no new member. This
    ends: a member off its CPU cannot create a thread, and after the drain
    every flagged member is off its CPU.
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
  queue the member twice. Both guards apply:
  - `continue` holds the state lock of the member across both steps. It clears
    the flag and, if the member is Ready, queues it, all under the one
    lock. `wake_process` queues only when the flag is clear, under the
    same lock.
  - `add_to_run_queue` is made idempotent: queueing a pid already on the
    queue changes nothing. So even a path that misses the lock cannot
    queue a member twice.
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
  but that would make a stopped child the only kind of child a parent
  exit ends.

### As built (branch `kernel-job-control`)

Writing the code showed the run queue already does more than the design
assumed. The code relies on that, and is simpler and stricter than the
text above in four places:

1. **The queue is not touched.** The run queue holds every Ready and
   Running pid, refuses duplicates in `insert`
   (`src/process/scheduler/dispatch/run_queue.rs`), and drops a pid only
   when it sleeps or exits. So a stop does not take a Ready member off the
   queue, a continue does not put one back, and `wake_process` is
   unchanged. A wake while stopped queues the member as it always did.
   The member stays queued but is never claimed, and nothing can be queued
   twice. Continue only clears the flag and wakes an idle CPU. This is what
   the Lean model `flag_change_keeps_state` says: the flag is the only
   thing that changes.
2. **`run_on` is gated too.** A preempted thread with nothing else to run
   used to run on through `run_on`
   (`src/process/scheduler/preemption/hand_off.rs`), which never went
   through `claim`. It now refuses a flagged thread under the same lock.
   The CPU then waits in `wait_out_stop`
   (`src/process/scheduler/preemption/yield_body/stopped.rs`): it runs
   whatever else is picked, and halts between picks, until `claim` hands
   the thread back after a continue.
3. **"Not running" means not in state Running.** The stop waits until no
   member is Running, not until no CPU `cpu_running` names it. A CPU
   waiting in `wait_out_stop` still holds the stack of the stopped thread but
   runs none of its code. A check on `cpu_running` would wait on such a
   CPU until the time limit.
4. **A target in the thread group of the caller is refused.** A thread
   parent is the thread that created it. Without this, a thread could stop
   its own group, itself included, with nothing left to continue it.
   `authorize` answers `ERRNO_PERM`, the same as for any pid that is not
   the child of the caller.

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
asked for. A shell racing its own `fg` gets an answer, not an error. A stop
whose wait reaches its limit returns `ERRNO_AGAIN`; the job is flagged, and
calling stop again finishes it.

**Who may call it.** the parent of Only the target: `get_parent_pid(target) ==
caller`, the same baseline `MkKill` uses.

- No capability widens it. ProcessControl and Admin do not apply, because
  job control is the business of a parent, not those of a supervisor.
- A target that is the thread of a foreign guest (`foreign::supervisor_of(target)`
  is set) gets `ERRNO_PERM`, so the personality stays the only authority
  over its guests.
- The parent check runs first, before anything about the target is
  looked at. A pid that is not the child of the caller gets `ERRNO_PERM`,
  whether it never existed, was reaped, or belongs to someone else. That
  single answer is what makes the call useless for probing which pids
  exist. The one other answer an ended target can get is `0`, for a zombie
  that is still the child of the caller, and a parent already knows its own
  children. This is the line `MkKill` draws.

**The capability table.** It is gated as `MkKill` and `MkWait` are, by
`caps.can_ipc()` (`src/syscall/contract/cap_table/mk_ipc.rs:39-40`). No new
capability bit is added and the grant changes of no capsule. A process that may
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
| `src/syscall/microkernel/job_decide.rs` (new) | a pure `decide(caller, pid, op, facts) -> Result<Act, Errno>` holding every argument, parent and foreign check, with the kernel facts it reads passed in, so it can be extracted and proved on its own |
| `src/syscall/microkernel/job.rs` (new) | reads the facts, calls `decide`, then `process::job::{stop, cont}` |
| `src/process/core/table/thread_spawn.rs` | a new thread inherits the flag of its creator under the state lock of the creator |
| `src/process/job.rs` (new) | `set_stopped`, `clear_stopped`, `for_each_in_group`, the reschedule interrupt, the sleeping wait for no member running, and the re-walk until nothing new is flagged |
| process control block | `stopped: AtomicBool` |
| `src/process/scheduler/selection/claim.rs` | refuse to claim a stopped process, under the state lock |
| `src/process/scheduler/dispatch/wake.rs` | queue a woken member only when its flag is clear, under the state lock |
| `src/process/scheduler/dispatch/run_queue.rs` | `add_to_run_queue` is idempotent |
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
  - a zombie target, which gets `0`; a reaped one, a pid that never
    existed and the child of another process, which all get `ERRNO_PERM`;
  - a member that never leaves its CPU before the limit, where the call
    returns `ERRNO_AGAIN` with the flag still set and a second stop
    finishes it;
  - a thread created by a member that is already flagged, which is born
    stopped;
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
  - a Kani harness: `add_to_run_queue` is idempotent;
  - a Kani harness: a thread created by a flagged creator is flagged;
  - a Kani harness: `decide` answers a zombie child `0`, and answers every
    pid that is not the child of the caller with the same `ERRNO_PERM`;
  - a Kani harness: the re-walk ends;
  - the Lean model already built by the verification session,
    `formal/Formal/Cap/Job.lean` (staging branch `formal/job-control-model`,
    commit `9aa92b0`). This change merges after it, and the kernel code is
    held to its theorems rather than to a second model:
    - `flag_change_keeps_state`: stop and continue touch no scheduling,
      capability or IPC state;
    - `stopped_never_queued`: a stopped thread is on no run queue. Together
      with `claim` precondition, this means a stopped thread takes no
      step;
    - `queued_at_most_once`: whatever wake races a continue, a thread is
      queued at most once;
    - `ready_unstopped_queued`: a wake held during a stop is not lost;
    - `job_authorized`: the parent of only a thread changes its flag, and only
      for a native thread;
    - `base_reachable`: every existing capability theorem still holds;
  - `decide` in a file of its own (`src/syscall/microkernel/job_decide.rs`),
    extracted (`tools/extraction`). It must be proved never to fail, and to
    refuse exactly as the table above says. Once the kernel branch builds,
    it goes to the verification session for that;
  - the cap-table extraction (`tools/extraction/regen.py --only cap_table`)
    regenerated and checked.
- **Zero holes:** no new capability, no widened check, and nothing reaches
  a process other than the native child of the caller.

## Settled in review

1. **Wait or return at once.** The call waits, sleeping between checks
   (TCB review), and bounded, sending the interrupt again and returning
   `ERRNO_AGAIN` at the limit with the flag left set (verification
   review).
2. **The unsafe suspend path.** The verification review asked for
   `pause_process` to move off it, or for it to be gated, in a change of
   its own. The TCB review found that nothing calls any of it. So it is
   deleted in a commit of its own, branch `kernel-drop-dead-suspend`,
   which goes further than either review asked.
3. **Ended pids.** The TCB review asked for `MkKill` answers, and the
   verification review for a single answer that cannot be used to probe.
   They agree: every pid that is not the child of the caller gets the same
   `ERRNO_PERM`, and the zombie child of only the caller gets `0`.
