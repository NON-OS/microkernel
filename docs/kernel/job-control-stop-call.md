# Stopping and continuing a child: the call, the changes and the proofs

The second page of [the job-control call](job-control-stop.md): the call as
the caller sees it, what changes file by file, and what must be proved
before it merges.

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

## Proofs required before merge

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

## Design choices

1. **Wait or return at once.** The call waits, sleeping between checks,
   and is bounded: at the limit it sends the interrupt again and returns
   `ERRNO_AGAIN` with the flag left set.
2. **The old suspend path.** `pause_process` and the suspend path under
   it have no caller; they are deleted in a change of their own rather
   than kept behind a gate.
3. **Ended pids.** Every pid that is not the child of the caller gets the same
   `ERRNO_PERM`, so the answer cannot be used to probe which pids exist;
   only the zombie child of the caller gets `0`.
