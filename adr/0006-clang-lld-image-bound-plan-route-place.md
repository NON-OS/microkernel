# ADR 0006, plan: unit 8, the place of a spawn given back at a kill

Part of the [route, built](0006-clang-lld-image-bound-plan-route-built.md)
page: the place a spawn holds for its child and the bytes its copies hold,
given back when the thread that holds them is killed. A host test is a
prediction of what a booted kernel does, not a claim that it does.

## The leak

A spawn holds a place in the table of children admitted and not yet
installed, and a call that copies artifacts holds its bytes; each was
given back by a drop alone. The tool form keeps both across the copies,
which yield between pieces
([`copy.rs:86`](../src/syscall/microkernel/capsule_load/copy.rs#L86 "yield_now")).
A thread killed while it yields never runs the drop: with several CPUs it
is parked for good
([`perform.rs:63`](../src/process/scheduler/preemption/yield_body/perform.rs#L63 "park_dead")),
and on one CPU its teardown takes it off the run queue. Each such kill
kept a place until the machine restarted; 64 of them refused every spawn
of the machine, EAGAIN, and a pid handed out again found the places of
the one before it.

## Built

- One record per place
  ([`PLACES`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_pending.rs#L28 "PLACES")):
  the parent it counts against, the thread that holds it, and a ticket
  no other place of the table has had. A `Hold` gives back the place of
  its ticket alone
  ([`give`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_pending.rs#L76 "give")),
  so a drop after the teardown gives back nothing, and never the place
  of a pid handed out again.
- The teardown of a thread, once it is a zombie, gives back every place
  and every record of bytes the thread holds
  ([`forget.rs:35`](../src/process/exit/forget.rs#L35 "give_back"),
  [`give_back`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_limits.rs#L68 "give_back"),
  [`src/syscall/microkernel/capsule_load/hold.rs:56`](../src/syscall/microkernel/capsule_load/hold.rs#L56 "give_back")).
  It runs on the kill of a thread on any CPU, parked or not.
- [`reserve`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_place.rs#L75 "reserve")
  asks whether the thread is alive under the lock of the count and the
  take, so a teardown before it is seen and one after it finds the
  place; the second step of the tool form refuses a place given back
  before that step
  ([`still`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_place.rs#L105 "still"),
  EAGAIN).
- Every install asks the place again once the child is in the process
  table, where every reserve after counts it as live, and before it can
  run ([`kept`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/place.rs#L29 "kept"),
  under the lock of the table:
  [`Placed::kept`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_kept.rs#L52 "kept")).
  A place the teardown of a killed thread gave back was counted by no
  reserve since: the child is torn down unrun, `SpawnError::Killed`. The
  signed form asks once its child owns its reply endpoint
  ([`install.rs:108`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L108 "kept")),
  so that teardown gives the reply name back. Each child form installs
  under its own process with its place
  ([`placed`](../src/kernel_core/process_spawn/capsule_spawn/attested_parent.rs#L81 "placed")),
  and refuses first, EPERM, a caller whose process is gone.
- The bytes keep the same records
  ([`src/syscall/microkernel/capsule_load/held_bytes.rs:98`](../src/syscall/microkernel/capsule_load/held_bytes.rs#L98 "reserve")),
  256 calls at once; a full ledger is ENOMEM, as the bound of
  [`hold`](../src/syscall/microkernel/capsule_load/hold.rs#L39 "hold") is.
- Lock order, as `child_limits.rs` and `hold.rs` state it: the table,
  then the read lock of the process table, then the state of a process.
  The teardown takes the table alone, by `lock_responsive`, since it may
  run with interrupts masked (the fault path of a group); so does the
  ask of an install, the child already in the process table.
- A full table prints
  `[SPAWN-LIMIT] parent pid=P place table full (256 spawns in flight) refused`
  ([`line`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_refused.rs#L30 "line")),
  never the line of a bound on live children.

One departure from the route page, on the bytes: step 1 must read the
root to test it, so that one copy is made before the hold and is not
counted against `IN_FLIGHT_MAX`. It is bounded by
[`UNHELD_MAX`](../src/security/local_build/tool_admit.rs#L38 "UNHELD_MAX"),
a root of 4096 bytes and a name of 32, at run time by `step_one`, at build
time by [`tool.rs:37`](../src/syscall/microkernel/proc_spawn/tool.rs#L37 "ROOT_MAX")
and [`named.rs:42`](../src/syscall/microkernel/proc_spawn/named.rs#L42 "UNHELD_MAX").
The hold counts the root from step 2 on.

## A full table

The table holds 256 places across all parents, each parent at most its
bound (64, or 4 for a tool). Spawns in flight together can fill it;
every spawn of the machine is then refused EAGAIN, with the full table
line, until one of them installs, fails or is torn down: as long as a
spawn lasts, the copies of the tool form included, never past a kill.
The ledger of bytes is the same with 256 calls, ENOMEM.

## Tests and reverts

- `kernel_proofs/src/spawn_bounds/`, plain and with the
  `nonos-dev-attest` feature: `teardown_tests.rs`, with `mem::forget`
  for the drop a killed thread never runs: a thread torn down gives its
  place back and those of other threads stay; a full table of torn down
  holders admits again; pid 77, four places of a tool, torn down, starts
  at zero; a drop after the teardown gives nothing back twice, and a
  late drop of the old 77 keeps the place of the new one; the second
  step refuses a place given back. `pending_tests.rs`: a dead thread
  holds nothing, the full table refuses every parent.
  `place_glue_tests.rs`: the two lines, the give-back after the zombie
  state, the ask of the thread in both reserves. `kept_tests.rs`, parent
  at 63 of 64: a teardown before the install, between the create and the
  ask, and after the ask, each leaves 64 live; `kept_threads_tests.rs`,
  4000 rounds of a killed spawn racing another; `kept_glue_tests.rs`,
  the ask in each install; `first_tests.rs`, EPERM first in every form.
  `reply_owner/refused_tests.rs` and `refused_order_tests.rs`: a signed
  install refused at its place leaves no reply name.
- `kernel_proofs/src/artifact_bounds/held_bytes_tests.rs`: the same over
  the bytes, with the bound of `IN_FLIGHT_MAX`.
- Reverts caught, each planted alone: the teardown giving back no place,
  or no bytes; a place or the bytes given back by pid without the
  ticket; either give-back left out of the teardown, or run before the
  zombie state; a dead thread admitted to a place or to bytes; the
  second step admitting a place given back; the full table printed as a
  bound; the install without the ask of the place (65 run within 200
  rounds), each install without it or after its steps, a place given
  back answered yes, a form installing without its place, a give-back by
  the plain lock; the signed ask before the adopt; the signed form
  asking its own process after the bound.

## Open

- The booted job that kills a tool while its copies yield: run time.
