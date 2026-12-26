# ADR 0004: where the stage books as built differ, second part

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md); the
[first part](0004-spawn-image-staged-in-frames-books.md) states why these
pages exist, the feature, the charge and the promise.

## The free of a run

The books zero a run one `UNIT_PAGES` unit a hold, with a pause between
units, before every free, through the zeroing of the allocator
([`staged.rs:60`](../src/memory/phys/allocator/staged.rs#L60 "pub(crate) fn phys_zero_held")), which refuses a
unit outside the directmap rather than skip it. Such a run is withheld from
the allocator, counted in `lost`, with the line `[STAGE] run withheld`
([`books_work.rs:78`](../src/syscall/microkernel/capsule_load/stage/books_work.rs#L78 "pub(crate) fn fault")): no run is
freed unzeroed. The free does not zero the run again: it is the reported
free of a run its owner zeroed, one hold that checks the run as
`free_contiguous` does and clears at most `RUN_MAX` bits
([`staged_hold.rs:38`](../src/memory/phys/allocator/staged_hold.rs#L38 "pub(crate) fn free_zeroed_reported")).
A run the quarantine keeps is zeroed again when its hold ends, since a
device may have written it. Each frame is zeroed once on every other path,
and the masked time of a free stays the row of the alloc page.

## The low water and the idle line

`low_water` is kept beside `promised` in the tuple the lock of the
allocator holds, not in `AllocatorState`, a file the extraction mounts,
and it is lowered in the one place every taker holds that lock
([`api.rs:37`](../src/memory/phys/allocator/api.rs#L37 "locked_counted")). The idle line
also names `lost`, the count of `STAGE_LOST`:
`[STAGE] idle free=F low=L entries=0 lost=X`
([`hands.rs:72`](../src/syscall/microkernel/capsule_load/stage/hands.rs#L72 "impl fmt::Display for Note")). The books also print
`[STAGE] orphan pid=N` when finalize leaves an entry to the drain, and
`[STAGE] promise refused pages=N parent=P` when a promise would break
`FRAME_RESERVE`, P the pid the load is for, so the stage lane tells the
reserve from every other ENOMEM, and from that of another process, and a
kill from a drain that never ran (`nonos-ci/attack_suite/stage_lines.py`):
the orphan line must name the pid of the installer the stage reaper killed.

## The staged load of a broker

- Step 6 also reads the arguments and their start environment, the trust
  anchor and the boot profile, and refuses on them; what it read is dropped
  there, and step 11 reads it all again past the last yield, so no value
  of step 6 lives across the stage
  ([`over_run.rs:88`](../src/syscall/microkernel/capsule_load/staged/over_run.rs#L88 "staged_refusals")).
- Step 11 reads the clock of the validity window again, not the one of
  step 6: the stage between can outlast a certificate
  ([`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/staged.rs:96`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/staged.rs#L96 "super::trust::now_ms()")).
- Step 11 reads the class of the parent again and refuses one that changed,
  EPERM ([`over_run.rs:77`](../src/syscall/microkernel/capsule_load/staged/over_run.rs#L77 "if class_of(caps) != self.call.class"));
  the C2 refusal of `create_flagged` is its own error, EPERM here
  ([`src/syscall/microkernel/capsule_load/errno.rs:47`](../src/syscall/microkernel/capsule_load/errno.rs#L47 "SpawnError::ParentEnded) => ERRNO_PERM")).
- Any other load error of step 12, the held run included, is `EACCES`, as
  `MkCapsuleLoad` maps a refused spawn
  ([`src/syscall/microkernel/capsule_load/errno.rs:65`](../src/syscall/microkernel/capsule_load/errno.rs#L65 "LoadError::Spawn(_) => ERRNO_ACCES")), not the
  `ENOEXEC` of `MkProcSpawn`.
- The digest of step 9 is tied to the run by its address and length, and
  the image of step 10 is made only over that run, hashed whole and in
  order ([`staging.rs:59`](../src/security/capsule_attest/image/staging.rs#L59 "pub fn staged")).
- The records are read whole into a buffer with no yield and moved into
  `RECORDS_MAX` places of the entry before the first yield of step 7
  ([`books_run.rs:34`](../src/syscall/microkernel/capsule_load/stage/books_run.rs#L34 "pub(crate) type Records")):
  the lock of the books allocates nothing (`hold_tests.rs`).

## Not built, and what the tests are

- A child a tool starts takes an account of its own, not the `Arc` of the
  tool the bounds page names: tool children start by `MkProcSpawn`, which
  stages nothing in this release
  ([ADR 0006](0006-clang-lld-image-bound-root.md)), so no charge of theirs
  reaches the books. It is built with the record that moves `MkProcSpawn`.
- Condition 6 of the first review holds for `MkCapsuleLoad` of the
  installer alone: the `MkProcSpawn` forms keep the heap path.
- The broker kill runs in the stage reaper, the one test capsule with
  ProcessControl, which the kernel starts under
  `nonos-capsule-stage-reaper`: a load by name is bounded by its parent
  (`bound.rs`), so no test capsule could pass that right on
  ([booted tests](0004-spawn-image-staged-in-frames-tests-booted.md)).
- `own_tests.rs`, `drain_tests.rs` and `share_tests.rs` explore every order
  of their steps on the host (`model.rs`), not under Kani; the one Kani
  harness is `reserve_kani.rs`, over the rule of a promise.
- The generic order of `sequence.rs`, which the kernel route calls, runs on
  the host over a recorder in place of the kernel steps, a refusal at each
  step included (`sequence_tests.rs`). The kernel steps themselves are not
  run there: what each asks inside, step 6 or the re-check before the
  child runs, is held by reading the source (`staged_tests.rs`,
  `wiring_tests.rs`).
