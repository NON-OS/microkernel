# Stopping and continuing a child: the job-control call

Proposed: not merged or built yet. One minimal call for shell job control.
This page says what it is for and how it works; [the call, the changes file
by file and the proofs before merge](job-control-stop-call.md) follow.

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
That is wrong in three ways on the SMP kernel as shipped:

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

The call itself, the files it changes, the proofs required before it
merges and the design choices are on [the next page](job-control-stop-call.md).
