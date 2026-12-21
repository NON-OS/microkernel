# ADR 0004: the second security review, each finding and where it is met

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status accepted
with conditions after the third security review.

The second security review rejected the revision, set twelve conditions
and found five claims false. Each finding was checked again against the
code on main, by file and line. All hold; two carry a correction.

## Claims the review showed false, and what replaces them

| Claim | Now |
|---|---|
| a killed thread no longer leaks anything (main page) | scoped to a staged call, whose records are in its entry from the first byte; the calls left on the path of today kept the leak of today, since fixed: their copies stay off the stack (main page, teardown page) |
| a new thread given the same pid or tgid finds none of it | withdrawn: charges go to an account with a token, never a tgid (bounds page) |
| the installer and every open application still stage | the installer serves a large image only for a launcher, and charges every load to the parent (installer page) |
| seven groups to hold all 52 spawn entries | withdrawn: the cost page states the reach of the spawn class within its share |
| every check that reads a digest takes a `MeasuredImage` | rule 4 restated: every verdict that can start a program, bound at the start to the image it maps (checks page) |

## Findings

**N1, major: any IPC holder makes the installer do broker work.** Holds
([`gate.rs:16`](../userland/capsule_installer/src/server/gate.rs#L16 "Any IPC holder"),
[`runner.rs:29`](../userland/capsule_installer/src/server/runner.rs#L29 "run"),
[`load_by_name.rs:62`](../userland/capsule_installer/src/server/handlers/load_by_name.rs#L62 "read"),
[`bound.rs:69`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L69 "on_behalf_of")).
Response: the first release stages for the installer alone; a large image
only for a launcher, the lengths before the read, one budget for all
senders that are not launchers, and the kernel charging a parent it binds
to the request served (installer page, revised as the
[recheck](0004-spawn-image-staged-in-frames-recheck.md) records).

**N2, major: a group that kills its own thread leaves its bounds.** Holds:
a thread has the group leader as parent
([`thread_spawn.rs:73`](../src/process/core/table/thread_spawn.rs#L73 "build_pcb"),
[`api.rs:83`](../src/process/core/api.rs#L83 "current_process_id")), so
`is_parent` admits a sibling
([`kill.rs:42`](../src/syscall/microkernel/kill.rs#L42 "is_parent")) with
IPC alone ([`mk_ipc.rs:46`](../src/syscall/contract/cap_table/mk_ipc.rs#L46 "MkKill")),
and the drain is one unit per tick per CPU
([`reclaim.rs:53`](../src/process/exit/reclaim.rs#L53 "drain_pending_teardowns")).
Response: a dying run stays charged to its account until freed, the
account zeroes its own dying runs before it stages again, and every class
is rated (bounds and teardown pages). The drain does not have to outrun
creation: creation waits on it.

**N3, major: a reused tgid under a `Live` member.** Holds
([`teardown.rs:69`](../src/process/exit/teardown.rs#L69 "release_names"),
[`src/process/exit/finalize.rs:101`](../src/process/exit/finalize.rs#L101 "leave_process"),
[`pid.rs:31`](../src/process/core/table/pid.rs#L31 "pid_taken")).
Response: the account token; `purge_for_new_pid` logs and never frees.

**N4, major: the drain across CPUs.** Holds: `reclaim_at_tick` runs on
every CPU ([`reclaim.rs:23`](../src/process/exit/reclaim.rs#L23 "reclaim_at_tick")).
Response: one owner per entry, `Live` to `Dying` to `Freed` under the
lock, the run freed only by the CPU that made it `Freed` (teardown page).

**N5, major: the record copy yields holding stack-owned heap.** Holds
([`copy.rs:86`](../src/syscall/microkernel/capsule_load/copy.rs#L86 "yield_now"),
[`bounds.rs:34`](../src/syscall/microkernel/capsule_load/bounds.rs#L34 "TRAILER_MAX")).
Response: each record copied with no yield into the entry; `Held` and
`IN_FLIGHT` not used by a staged call; the heap of records bounded at
`STAGE_ENTRIES` x 401 408 bytes (teardown page).

**N6, minor: the promise arithmetic.** Holds
([`populate_page.rs:45`](../src/elf/loader/core/load_segment/populate_page.rs#L45 "allocate_frame")).
Response: checked sums with no subtraction, and the scope of the reserve
stated (alloc page).

**N9, minor: rule 4 overclaims.** Holds
([`sign.rs:53`](../src/security/local_build/sign.rs#L53 "verify"),
[`release_child.rs:64`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/release_child.rs#L64 "Admitted")),
with a correction: `copies::find` is `pub(crate)`
([`mod.rs:66`](../src/kernel_core/process_spawn/capsule_spawn/admitted_copies/mod.rs#L66 "find")),
not `pub`; it still takes a bare digest. Response: verdict types (checks page).

**N10, minor: the serial lines.** Holds, with a correction: lines 5 to 8
of `tail.rs` are the license header; the standard image and `MkLogTail`
are named at [`tail.rs:18`](../src/sys/serial/tail.rs#L18 "MkLogTail").
Response: no address off a debug image, the idle line once a second.

**N11, minor: the lock duty is unbounded.** Holds
([`api.rs:30`](../src/memory/phys/allocator/api.rs#L30 "locked")).
Response: a rate for every class and a search gate per class.

**N13, minor: `Kept` treated as benign.** Holds
([`quarantine.rs:17`](../src/memory/phys/quarantine.rs#L17 "device")).
Response: the claim refuses quarantined frames, the start asks again
before the child runs, and `Kept` is an integrity line.

**Dropped by the merge, N7, N8 and N12.** Met all the same: an open
account holds `OPEN_SHARE / 2`, the rate lives in the account with no
table to fill, and a stale entry is reclaimed at the next call.

## Conditions

| Cond. (finding) | Met by | Test (under `userland/`, or the kernel) |
|---|---|---|
| 1 (N5), records owned by the entry | teardown page | `kernel_proofs/src/stage_books/records_tests.rs`; `capsule_spawn_proof/src/stage_kill_points.rs`: a kill at the record copy, a search yield and a zeroing yield, 100 rounds each, heap free bytes as before |
| 2 (N4), the drain claims its work | teardown page | `kernel_proofs/src/stage_books/drain_tests.rs`, Kani, 2 to 4 `step_dying` on one entry: one free, no write after it; `stage_kill_points.rs` on a 4-CPU guest: no `DoubleFree`, `STAGE_LOST` 0 |
| 3 (N3), no count on a tgid | account token (bounds page), purge (teardown page) | `kernel_proofs/src/stage_books/reuse_tests.rs`: M running as L is finalized and pid L handed out; the new account reads 0; the run of M freed once, after M parks |
| 4 (N2), dying runs keep counting | bounds and teardown pages | `kernel_proofs/src/stage_books/account_tests.rs`; `capsule_attack/src/stage_selfkill.rs`: for 60 s A stages 16 MiB and B kills A; a second app stages 16 MiB each second; never over 2 open entries |
| 5 (N1), the installer as a deputy | installer page | `installer_proofs/tests/handlers_host/load_gate_tests.rs`, `capsule_attack/src/load_flood.rs`, `kernel_proofs/src/stage_books/parent_class_tests.rs` |
| 6 (N6), promise arithmetic | alloc page | `kernel_proofs/src/stage_books/reserve_tests.rs` with ordinary allocations interleaved: no wrap, no admission when `free < promised + pages + keep` |
| 7 (N7, N8), open share and rate | bounds page | `kernel_proofs/src/stage_books/share_tests.rs`; `capsule_spawn_proof/src/stage_crowd.rs`: 64 child groups of a ProcessSpawn parent never make a third app EAGAIN |
| 8 (N9), verdicts bound to the image | checks page | `kernel_proofs/src/artifact_bounds/measured_tests.rs`, the callers of `of` listed; `verdict_tests.rs` beside it: a forced mismatch fails |
| 9 (N10), serial lines | alloc page | `capsule_attack/src/stage_tail.rs` on a standard image: after 1 000 stages no address in `MkLogTail`, an older `[CAP-DENY]` line kept |
| 10 (N11), lock duty | bounds and alloc pages | `kernel_proofs/src/stage_books/gate_tests.rs`; `stage_masked` with 8 spawn searchers on a map with no free run |
| 11 (N12), a stale entry | teardown page | `kernel_proofs/src/stage_books/stale_tests.rs`: a leaked entry reclaimed by the next call of the thread |
| 12 (N13), `Kept` | alloc page | `kernel_proofs/src/stage_books/quarantine_tests.rs`: no run claimed over a hold; a hold set between measure and start ends the child, ENOEXEC; a `Kept` free writes the integrity line |

The earlier conditions keep their tests (tests page). The kill tests of
conditions 1 to 4 run on a booted SMP guest before any later record.
