# ADR 0004: the security review, each finding and where the design meets it

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status accepted
with conditions after the third security review.

The review rejected the first version and set seven conditions. Each
finding was checked again against the code on main. All hold; three carry
a correction, stated with its file and line.

## Findings

**F1, critical: a thread killed mid-stage leaks the run, its counts and
its entry.** Holds. `yield_now` reaches `perform_yield_inline`
([`backend.rs:47`](../src/process/scheduler/contract/backend.rs#L47 "perform_yield_inline")),
which parks a dead pid
([`perform.rs:63`](../src/process/scheduler/preemption/yield_body/perform.rs#L63 "park_dead"))
for good ([`park.rs:34`](../src/process/exit/park.rs#L34 "park")). The
heap copy and the reservation of today leak the same way
([`src/syscall/microkernel/capsule_load/held_bytes.rs:83`](../src/syscall/microkernel/capsule_load/held_bytes.rs#L83 "Drop"),
[`copy.rs:86`](../src/syscall/microkernel/capsule_load/copy.rs#L86 "yield_now")).
Response: the books own every resource of a call and finalize gives them
back ([teardown](0004-spawn-image-staged-in-frames-teardown.md)). The
review named teardown, the reaper and `park_dead` as release points; the
design uses finalize instead, the one point every teardown reaches after
no CPU is on the tables of the pid, and says on the teardown page why the
other three cannot zero the run.

**F2, major: the reserve was a snapshot.** Holds. The loader reads its
count under the allocator lock
([`api.rs:92`](../src/memory/phys/allocator/api.rs#L92 "phys_total_free_frames"))
but lets the lock go before it takes a frame
([`map_image.rs:66`](../src/elf/loader/core/map_image.rs#L66 "total_free_frames")),
so it is a snapshot in substance, as the review says. Response: a claim
with its reserve and a promise for the loader
([alloc](0004-spawn-image-staged-in-frames-alloc.md)).

**F3, major: masked work grew with RAM.** Held: the free count and the
run search read every bit under
[`api.rs:32`](../src/memory/phys/allocator/api.rs#L32 "locked"); a counter
([`view.rs:68`](../src/memory/phys/bitmap/view.rs#L68 "set")) and a word scan
([`word_scan.rs:68`](../src/memory/phys/bitmap/word_scan.rs#L68 "scan_high")) replace them.
Response: a counter, a word scan in stretches, a table of microseconds and
a benchmark, and a rate for open callers.

**F4, major: one ProcessSpawn group could starve the installer.** Holds,
with a correction: the Terminal holds ProcessSpawn on a development
kernel alone
([`src/userspace/capsule_terminal/spawn.rs:61`](../src/userspace/capsule_terminal/spawn.rs#L61 "dev_build_caps"));
the line the review cites,
[`store_start.rs:18`](../userland/capsule_terminal/src/term/terminal/store_start.rs#L18 "ProcessSpawn"),
is a comment. On a release image a signed capsule whose manifest asks for
ProcessSpawn holds it
([`Capsule.mk:23`](../userland/capsule_js/Capsule.mk#L23 "ProcessSpawn")),
so the finding stands. Response: shares and entries carved out per class
([bounds](0004-spawn-image-staged-in-frames-bounds.md)).

**F5, major: the pairing of digest and bytes was not held by types.**
Holds, with two corrections. The first version did list
[`gate.rs:37`](../src/syscall/microkernel/capsule_verify/gate.rs#L37 "verify_measured")
in its step 5 and in where the digest comes from; it hashes through
[`measured.rs:72`](../src/security/capsule_attest/image/measured.rs#L72 "measure"),
not itself. It did miss
[`identity.rs:60`](../src/userspace/capsule_install/identity.rs#L60 "MeasuredImage::of"),
[`attack_line.rs:47`](../src/userspace/attest_refusal/attack_line.rs#L47 "verify_measured")
and a caller the review does not name,
[`local_verify.rs:51`](../src/syscall/microkernel/local_verify.rs#L51 "answer_digest").
The visibility the review offers,
`pub(in crate::kernel_core::process_spawn)` on an item of
`crate::security`, does not compile: Rust restricts a visibility only to
an ancestor module. Response: types, on the
[checks](0004-spawn-image-staged-in-frames-checks.md) page.

**F6, minor: the stage ran before the cheap refusals.** Holds
([`child.rs:43`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs#L43 "child_limits"),
[`spawn.rs:38`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/spawn.rs#L38 "decode_manifest")),
and on the local form too, which the review does not name
([`local_child.rs:45`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs#L45 "child_limits")).
Response: steps 6 and 11 of the checks page.

**F8, minor: zeroing and quarantine.** Holds
([`src/memory/phys/allocator/free_run.rs:91`](../src/memory/phys/allocator/free_run.rs#L91 "swallow"),
[`src/memory/phys/quarantine.rs:68`](../src/memory/phys/quarantine.rs#L68 "swallow")).
Response: the whole run zeroed on every path and a reported free.

**Dropped by the merge, F7 and F9.** Not reinstated as conditions. The
order of the two locks is stated all the same, since the design needs it:
they are never held together (teardown page).

## Conditions

| Cond. (finding) | Met by | Test (new file under `userland/`, or the kernel) |
|---|---|---|
| 1 (F1), release without `Drop` | entry keyed by a token; `finish` and `orphan`; tick drain (teardown page) | `kernel_proofs/src/stage_books/own_tests.rs`, `capsule_attack/src/stage_kill.rs`, `capsule_spawn_proof/src/stage_kill.rs` |
| 2 (F2), reserve with the claim | `phys_alloc_contiguous_keeping`, `phys_promise` (alloc page) | `kernel_proofs/src/stage_books/reserve_tests.rs`, `capsule_spawn_proof/src/stage_reserve.rs` |
| 3 (F3), bounded masked work | counter, word scan of 4 096 words a stretch, table of microseconds, rate of 8 a second (alloc and bounds pages) | `kernel_proofs/src/phys_word_scan_tests.rs`, kernel `sys/bench/suite/stage_masked.rs`, `capsule_attack/src/stage_rate.rs` |
| 4 (F4), reserved shares | `BROKER_SHARE`, `OPEN_SHARE`, `SPAWN_SHARE`, entries 4, 8 and 52 (bounds page) | `kernel_proofs/src/stage_books/share_tests.rs`, `capsule_spawn_proof/src/stage_share.rs` |
| 5 (F5), pairing by type | `MeasuredImage`, `verify_measured`, `answer_digest`, `spawn_measured` (checks page) | `kernel_proofs/src/artifact_bounds/measured_tests.rs` |
| 6 (F6), stage last | steps 6, 8 and 11 (checks page) | `kernel_proofs/src/artifact_bounds/order_tests.rs` |
| 7 (F8), zeroing and quarantine | whole run zeroed (teardown page), `Freed`, `Kept`, `Refused` (alloc page) | `kernel_proofs/src/stage_books/zero_tests.rs`, `kernel_proofs/src/stage_books/quarantine_tests.rs` |

The test of condition 2 as the review words it asks three groups for
`free - FRAME_RESERVE - 1` pages each, which no class can stage while the
spawn class is held to 16 MiB. The capsule brings `free` down with
anonymous memory of its own instead, so the same race happens at 4 096
pages ([tests](0004-spawn-image-staged-in-frames-tests.md)).

**The recommendation** to keep ProcessSpawn at 16 MiB until conditions 1
to 4 pass is adopted as written (bounds page).

## A review of the revision

**R1, major: a dying entry under a pid used again.** Holds: a pid is
handed out again once the process table and the capability tables let it
go ([`pid.rs:31`](../src/process/core/table/pid.rs#L31 "pid_taken")), and
finalize ends with that release
([`src/process/exit/finalize.rs:64`](../src/process/exit/finalize.rs#L64 "terminate_process")),
while the drain may still be zeroing the run. The first response cleared
the pid and tgid of a dying entry at `orphan`; the second security review
showed the tgid can be reused while a member is still `Live` (N3 of the
[third review](0004-spawn-image-staged-in-frames-review-3.md)). Response
as revised: every charge goes to an account with a token never reused,
no count keys on a pid or tgid, and `purge_for_new_pid` only logs (teardown
page). Test: `kernel_proofs/src/stage_books/reuse_tests.rs`.
