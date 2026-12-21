# ADR 0004: who owns a staged run, and how every path gives it back

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status accepted
with conditions after the third security review. A step
number names a step of the [checks](0004-spawn-image-staged-in-frames-checks.md) page.

## Why not `Drop`

A thread killed while it yields never returns: the yield sends a dead pid
to `park_dead`
([`perform.rs:63`](../src/process/scheduler/preemption/yield_body/perform.rs#L63 "park_dead")),
which never comes back ([`park.rs:34`](../src/process/exit/park.rs#L34 "park")),
so nothing on its kernel stack is dropped. Release must not depend on the
stack, and nothing a call holds across a yield may live only there.

## The entry

An entry of the books holds: the pid of the calling thread while it is
`Live`; a clone of the `Arc` of the account it is charged to (bounds
page); the class; the record buffers of step 5; the run, its physical
start and its page count; the frames the loader was promised and has not
taken; how far the run is zeroed; a state, `Live`, `Dying` or `Freed`;
and, while `Dying`, the CPU that owns its next unit of work, if any. It
names no tgid. A thread is in one call at a time, so the pid of a `Live`
entry is unique, and it stays the pid of that thread until `orphan` runs
in its finalize, before the pid is let go.

**The records are the entry from the first byte.** The trailer copy
yields once mid-copy, its buffer kept on the shelf of copied.rs:
`read_blob` yields between pieces of 256 KiB
([`copy.rs:86`](../src/syscall/microkernel/capsule_load/copy.rs#L86 "yield_now"))
and a trailer is up to 260 KiB
([`bounds.rs:34`](../src/syscall/microkernel/capsule_load/bounds.rs#L34 "TRAILER_MAX"),
[`bounds.rs:38`](../src/syscall/microkernel/capsule_load/bounds.rs#L38 "PIECE")).
A staged call copies each record in one piece with no yield and moves the
buffer into its entry before the call next yields, so every yield of a
staged call (the search stretches, the stage units, the zeroing) comes
with all its heap in the entry. `Held`, `IN_FLIGHT` and the heap floor
([`hold.rs:39`](../src/syscall/microkernel/capsule_load/hold.rs#L39 "hold"))
are not used by a staged call: the record heap of all staged calls is
bounded by the table, `STAGE_ENTRIES` x 401 408 = 25 690 112 bytes. The
calls left on the path of today keep `Held` as it is.

## The release paths

1. **Return.** Every handler that stages has one exit, `stage::finish`,
   on every return; a glue test checks that none returns around it.
   `finish` drops the records, zeroes the whole run, one `SERVE_UNIT` at a
   time with a yield after each, recording the progress in the entry,
   then frees the run and removes the entry.
2. **Teardown.** Process finalize calls `stage::orphan(pid)`.
   [`finalize_teardown`](../src/process/exit/finalize.rs#L15 "finalize_teardown")
   runs only from the drain of queued teardowns, which takes a pid only
   once no CPU is on its tables
   ([`pending.rs:51`](../src/process/exit/pending.rs#L51 "cpu_on_tables")).
   Every teardown queues its pid
   ([`teardown.rs:103`](../src/process/exit/teardown.rs#L103 "enqueue")),
   group members included
   ([`teardown.rs:105`](../src/process/exit/teardown.rs#L105 "end_members")).
   So the dead thread never touches the run again. `orphan` drops the
   records of the `Live` entry of the pid, gives back an unused promise
   and makes it `Dying`, in one hold of the lock of the books.
3. **A stale entry.** At step 4, a `Live` entry under the pid of the
   caller can only be one a handler left without `finish`; it is made
   `Dying` with a `[STAGE] stale entry pid=P` line before a new one is
   taken.

Neither `teardown` nor `park` releases the run: `teardown` runs from any
CPU while the thread may still be copying, and `park` runs masked inside
the yield. The reaper holds nothing a stage took
([`reap_log.rs:61`](../src/process/exit/reap_log.rs#L61 "reap_exit_status")).

## The drain of dying runs, across CPUs

`reclaim_at_tick` runs on the timer of every CPU
([`reclaim.rs:23`](../src/process/exit/reclaim.rs#L23 "reclaim_at_tick")),
at a tick that holds no kernel lock, beside the device wipes
([`reclaim.rs:59`](../src/process/exit/reclaim.rs#L59 "step_wipes")).
`stage::step_dying` works by these rules, each under the lock of the books:

- It takes a `Dying` entry with no owner and makes this CPU its owner,
  or does nothing. An owned entry is never touched by another CPU.
- It lets the lock go, zeroes the next `SERVE_UNIT`, takes the lock,
  records the progress and clears the owner.
- When the progress reaches the end, the owner makes the entry `Freed`
  before it clears the owner: the one change to `Freed`, made once. Only
  the CPU that made it frees the run, outside the lock and with no yield
  between, then removes the
  entry and gives its charge back to the account.

`Live` to `Dying` is made only by `orphan` or the stale check, `Dying`
to `Freed` only by the owner of the last unit, and no path reads or
writes the run of a `Freed` entry. So the run is freed once, and no zero
is written after the free. `finish` follows the same rules for its own
entry. One unit a tick per CPU drains 256 MiB (4 096 units) in at most
41 s on one CPU. A call whose account has no entry left first owns and
zeroes the dying runs of its own account, so a group that kills its own
threads pays for their zeroing before it stages again, at the take alone ([books](0004-spawn-image-staged-in-frames-books.md#the-charge-of-an-account)).

## A pid used again

A tgid is a pid, freed at the end of finalize
([`src/process/exit/finalize.rs:64`](../src/process/exit/finalize.rs#L64 "terminate_process")),
and the capability table of a group closes at teardown
([`teardown.rs:69`](../src/process/exit/teardown.rs#L69 "release_names"),
[`src/process/exit/finalize.rs:103`](../src/process/exit/finalize.rs#L103 "leave_process")),
so pid L can be handed out while a member of the group of L is still
mid-copy. No count keys on it: the share of a new process given pid L is
its own new account. `purge_for_new_pid`
([`pid.rs:42`](../src/process/core/table/pid.rs#L42 "purge_for_new_pid"))
only checks the books for a `Live` entry under the pid it hands out; none
can exist, and one found is left as it is with a
`[STAGE] live entry at reuse pid=P` line. It never makes an entry `Dying`
and never frees: a broken rule leaks a run, it never frees one in use.

## Zeroing and lock order

The whole run is zeroed before every free: a copy that faults partway
leaves stale bytes in the rest, and
[`free_contiguous`](../src/memory/phys/allocator/contiguous.rs#L71 "free_contiguous")
does not zero. The run is never `AllocFlags::ZERO` at claim
([`contiguous.rs:62`](../src/memory/phys/allocator/contiguous.rs#L62 "ZERO")).
The lock of the books and the lock of the allocator are never held
together.
