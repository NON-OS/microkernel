# ADR 0004: where the stage books as built differ

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md). The
[bounds](0004-spawn-image-staged-in-frames-bounds.md),
[teardown](0004-spawn-image-staged-in-frames-teardown.md),
[alloc](0004-spawn-image-staged-in-frames-alloc.md) and
[checks](0004-spawn-image-staged-in-frames-checks.md) pages state the rules
of the stage books; this page states where the books as built read a rule
those pages leave open, or keep it in another place, and why. None of them
widens what a caller can take. The free of a run, the idle line, the
staged load of a broker and what the tests are, are on the
[second part](0004-spawn-image-staged-in-frames-books-run.md).

## Behind a feature

The staged route and the books build only with the cargo feature
`nonos-staged-load`, off until a runner round shows the booted stage tests
pass (C0 of the [fourth review](0004-spawn-image-staged-in-frames-review-4.md)).
Without it the kernel takes the route of main. The installer loads from
the heap as every caller does
([`handle.rs:50`](../src/syscall/microkernel/capsule_load/handle.rs#L50 "nonos-staged-load")), and finalize, the tick
and a pid handed out again call the empty books of
[`stage_off.rs:23`](../src/syscall/microkernel/capsule_load/stage_off.rs#L23 "pub(crate) fn orphan"). None of the stricter
rules the staged load brings runs: a broker binds any queued call of the
pid it took last, owed its reply or not
([`served.rs:82`](../src/syscall/microkernel/ipc/pending_reply/served.rs#L82 "fn owed(_: &Entry) -> bool")), and a parent
binds as a process named and its call served
([`parent_bind.rs:42`](../src/kernel_core/process_spawn/capsule_spawn/parent_bind.rs#L42 "get_process(raw).is_some() && queued.is_some()")),
a child enters the table with no C2 hold
([`create.rs:116`](../src/process/core/table/create.rs#L116 "PROCESS_TABLE.add(pcb);")), no block holds a stage
account and no hold of the allocator moves the low water
([`api.rs:56`](../src/memory/phys/allocator/api.rs#L56 "fn lower(_: &AllocatorState, _: &mut usize) {}")), each as on main.
`route_off_tests.rs` pins each of these, and `kernel_proofs` runs the
rule of the owed call in both arms, the second in a lane of its own.

No kernel feature reaches a capsule build, so the installer has a cargo
feature of its own, also `nonos-staged-load`: with it a launcher image is
read into a mapping and each record capped at its kernel bound; without
it the read is that of main, the file as main had it
([`load_by_name.rs:20`](../userland/capsule_installer/src/server/handlers/load_by_name.rs#L20 "nonos-staged-load")).
Only the stage lane turns it on, with `NONOS_STAGE_TESTS=1`
([`43-store-stage.mk:42`](../mk/43-store-stage.mk#L42 "installer_CARGO_FEATURES")), and
`installer_proofs` tests both arms. The flip of the feature turns it on
for every build and raises `MAX_ARTIFACT` from `ELF_MAX`, 16 MiB, to the
256 MiB of the bounds page
([`artifacts.rs:32`](../userland/capsule_installer/src/server/handlers/load_by_name/artifacts.rs#L32 "MAX_ARTIFACT")).

## The charge of an account

- One account holds at most `STAGE_GROUP` frames of the broker and spawn
  classes each and of every class together, and at most half the open share
  for the open class
  ([`books_claim.rs:35`](../src/syscall/microkernel/capsule_load/stage/books_claim.rs#L35 "pub(crate) fn charge"),
  [`account.rs:101`](../src/syscall/microkernel/capsule_load/stage/account.rs#L101 "pub(crate) fn add_frames")). The bounds page states the
  total and the open half; the per class cap is the same total read per
  class, so a broker call at the broker bound can still stage.
- An image past the share of its class or of one account is refused at
  step 3, ENOMEM, not step 8: it can never be charged on the machine
  ([`class.rs:40`](../src/syscall/microkernel/capsule_load/staged/class.rs#L40 "pub(crate) fn fits")).
- A call zeroes the dying runs of its own account only at the take of
  step 4, when the class or the account has no entry left, and at most
  `RUN_STEPS` steps for each entry the account may hold (`take_tests.rs`)
  ([`flow_take.rs:71`](../src/syscall/microkernel/capsule_load/stage/flow_take.rs#L71 "DyingOf")), never when the
  frames of step 8 are refused: at step 8 it holds the search gate of its
  class, and zeroing up to 256 MiB there would hold the gate of every other
  call of the class.

## The promise of a run

The alloc page gives the promise to a load and does not say when a staged
call makes one. The books make it at the claim of step 8, with no yield
between the promise, its move into the entry and the charge, and none
before the search of the claim starts
([`flow_call.rs:60`](../src/syscall/microkernel/capsule_load/stage/flow_call.rs#L60 "pub(crate) fn claim")), so no call
waiting at the gate holds frames promised. The search yields between its
holds. The claim takes its run from that promise, `FRAME_RESERVE` kept
once beyond every other promise
([`staged_hold.rs:29`](../src/memory/phys/allocator/staged_hold.rs#L29 "pub(crate) fn claim_promised")), and the
promise is given back, with the lock of the books let go, once the run is
recorded or the promise, the charge or the claim refused. The call owns
its entry from the charge to that record
([`books_claim.rs:50`](../src/syscall/microkernel/capsule_load/stage/books_claim.rs#L50 "e.owner = Some(Worker::Call(t.pid));")),
so no drain settles it while the call runs. A thread killed in the yields
of the search never returns to record a run or give the charge back:
`orphan` makes its entry `Dying` and ends that ownership
([`books.rs:83`](../src/syscall/microkernel/capsule_load/stage/books.rs#L83 "if e.owner == Some(Worker::Call(pid))")), and the drain
gives the entry and its charge back (`claim_tests.rs`). Nothing of the call
it never returns to owns heap: the call names the account of the parent by
its token, and the take asks for the account at each admit and drops it
with that hold, never across a pause of its reclaim
([`flow_take.rs:84`](../src/syscall/microkernel/capsule_load/stage/flow_take.rs#L84 "fn admit")),
and the values the checks of step 6 clear are built again at step 11, past
the last yield ([`over_run.rs:88`](../src/syscall/microkernel/capsule_load/staged/over_run.rs#L88 "staged_refusals")), as `take_pause_tests.rs` and `staged_residue_tests.rs` hold. A run claimed for
an entry made `Dying` before its record is handed to that entry and so to
the drain, which zeroes and frees it
([`books_claim.rs:88`](../src/syscall/microkernel/capsule_load/stage/books_claim.rs#L88 "pub(crate) fn adopt")); counted
lost only if the entry is gone, which finalize never lets happen
(`adopt_tests.rs`). The loader of the child keeps its own promise, as the
alloc page states (`FramePromise`).
