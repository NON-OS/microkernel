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
([`copy.rs:85`](../src/syscall/microkernel/capsule_load/copy.rs#L85 "yield_now")).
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
  ([`give`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_pending.rs#L77 "give")),
  so a drop after the teardown gives back nothing, and never the place
  of a pid handed out again.
- The teardown of a thread, once it is a zombie, gives back every place
  and every record of bytes the thread holds
  ([`forget.rs:37`](../src/process/exit/forget.rs#L37 "give_back"),
  [`give_back`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_limits.rs#L66 "give_back"),
  [`hold.rs:51`](../src/syscall/microkernel/capsule_load/hold.rs#L51 "give_back")).
  It runs on the kill of a thread on any CPU, parked or not.
- [`reserve`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_place.rs#L74 "reserve")
  asks whether the thread is alive under the lock of the count and the
  take, so a teardown before it is seen and one after it finds the
  place; the second step of the tool form refuses a place its teardown
  gave back
  ([`still`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_place.rs#L104 "still"),
  EAGAIN).
- The bytes keep the same records
  ([`reserve`](../src/syscall/microkernel/capsule_load/held_bytes.rs#L91 "reserve")),
  256 calls at once; a full ledger is ENOMEM, as the bound of
  [`hold`](../src/syscall/microkernel/capsule_load/hold.rs#L39 "hold") is.
- Lock order, as `child_limits.rs` and `hold.rs` state it: the table,
  then the read lock of the process table, then the state of a process.
  The teardown takes the table alone and holds none of the others.
- A full table prints
  `[SPAWN-LIMIT] parent pid=P place table full (256 spawns in flight) refused`
  ([`line`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_refused.rs#L30 "line")),
  never the line of a bound on live children.

One departure from the route page, on the bytes: step 1 must read the
root to test it, so that one copy is made before the hold and is not
counted against `IN_FLIGHT_MAX`. It is bounded by
[`UNHELD_MAX`](../src/security/local_build/tool_admit.rs#L38 "UNHELD_MAX"),
4096 bytes per call in flight, at run time by `step_one` and at build
time by the asserts of
[`tool.rs:37`](../src/syscall/microkernel/proc_spawn/tool.rs#L37 "ROOT_MAX")
against both `ROOT_MAX`. The hold counts the root from step 2 on.

## A full table

The table holds 256 places across all parents, each parent at most its
bound (64, or 4 for a tool). Spawns in flight together can fill it; every
spawn of the machine is then refused EAGAIN, with the full table line,
until one of them installs, fails or is torn down. The refusal is bounded
by the table and lasts as long as a spawn does, the copies of the tool
form included; it no longer outlives a kill. The ledger of bytes is the
same with 256 calls, ENOMEM.

## Tests and reverts

- `kernel_proofs/src/spawn_bounds/`, plain and with
  `--features nonos-dev-attest`: `teardown_tests.rs`, with
  `mem::forget` in place of the drop a killed thread never runs: a
  thread torn down gives its place back and the places of other threads
  stay; a full table of torn down holders is left empty and admits again;
  pid 77, four places of a tool, torn down, starts at zero; a drop after
  the teardown gives nothing back twice, and a late drop of the old 77
  keeps the place of the new one; the second step refuses a place given
  back. `pending_tests.rs`: a dead thread holds nothing, the full table
  refuses every parent, the asks under one lock. `place_glue_tests.rs`:
  the two lines, the give-back in the teardown after the zombie state,
  the ask of the thread in both reserves.
- `kernel_proofs/src/artifact_bounds/held_bytes_tests.rs`: the same over
  the bytes, with the bound of `IN_FLIGHT_MAX`.
- Reverts caught, each planted alone: the teardown giving back no place,
  or no bytes; a place or the bytes given back by pid without the
  ticket; either give-back left out of the teardown, or run before the
  zombie state; a dead thread admitted to a place or to bytes; the second
  step admitting a place given back; the full table printed as a bound.

## Open

- With several CPUs a thread killed while it runs in the kernel on
  another CPU runs on to its next yield. Its place is given back at the
  teardown, so a spawn of the signed, local, release or copy form that
  reaches its install meanwhile starts one child past the bound of its
  parent, counted live from then on; the tool form refuses it at the
  second step.
- The booted job that kills a tool while its copies yield and spawns
  again: run time.
