# ADR 0004 and ADR 0006: a check of the revision before the third review

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status accepted
with conditions after the third security review. An
independent check of the revision for the
[third review](0004-spawn-image-staged-in-frames-review-3.md) found six
faults, four in ADR 0004 and two in
[ADR 0006](0006-clang-lld-image-bound.md). Each was checked against the
code on main, by file and line. All six hold, and each is fixed.

**R1, major: the installer could not ask the caps of a sender.** Holds.
Rule 2 of the installer weighed the installed caps against what the
kernel says the sender holds, but `MkCapsOf` answers one right and never
a mask
([`rule.rs:17`](../src/syscall/microkernel/caps_of/rule.rs#L17 "one right")),
for two askable bits alone
([`rule.rs:30`](../src/syscall/microkernel/caps_of/rule.rs#L30 "ASKABLE")),
EINVAL for any other
([`rule.rs:48`](../src/syscall/microkernel/caps_of/rule.rs#L48 "EINVAL")).
Response: the check is withdrawn and `MkCapsOf` is not widened; caps past
the parent stay refused by the kernel bound at the load
([`bound.rs:71`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L71 "missing")),
and the read before it is held by the budget of R2. Met on the
[installer](0004-spawn-image-staged-in-frames-installer.md) page, rule 2.
Test: `kernel_proofs/src/syscall/microkernel/caps_of/tests.rs`, kept:
`ASKABLE` is still the two bits.

**R2, major: the quota per sender bounded no total.** Holds. The installer
serves one request at a time
([`runner.rs:28`](../userland/capsule_installer/src/server/runner.rs#L28 "run")),
a parent may hold 64 live children
([`child_bounds.rs:23`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs#L23 "MAX_LIVE_CHILDREN")),
and a table of 64 rows keyed on a pid is a shared table they fill. The
flood test sent only images refused before any read. Response: one budget,
32 MiB of reads a second, for all senders that are not launchers, keyed on
no pid, refused before any vfs call once spent. The claim that no crowd
delays a launch is withdrawn for a bound: at most 63 requests ahead
([`share.rs:29`](../src/syscall/microkernel/ipc/pending_reply/share.rs#L29 "MAX_PER_SERVICE")),
reading at most the budget each second. Eight callers filling the 64
places of the queue, so that a launcher gets EBUSY, is a limit of today
stated as open. Met on the installer page, rule 3 and the wait. Tests:
`installer_proofs/tests/handlers_host/load_gate_tests.rs`, and
`capsule_attack/src/load_flood.rs` sending loads of 16 MiB that pass
every refusal of the installer, the costly path.

**R3, major: doc_cite failed on six citations.** Holds. `spec.rs` moved
on main: `SANDBOX_CAPS` is at
[`src/userspace/tool_capsules/spec.rs:88`](../src/userspace/tool_capsules/spec.rs#L88 "SANDBOX_CAPS"),
`spawn_with_args` at
[`src/userspace/tool_capsules/spec.rs:100`](../src/userspace/tool_capsules/spec.rs#L100 "spawn_with_args"),
`spawn_verified` at
[`src/userspace/tool_capsules/spec.rs:121`](../src/userspace/tool_capsules/spec.rs#L121 "spawn_verified").
Response: the six citations of the ADR 0006 pages are moved, and doc_cite
on every page of both records holds.

**R4, minor: the class of the children of a tool.** Holds. A tool holds
ProcessSpawn, so its class is spawn, 8 entries an account of 52, not
open; and in the first release a tool-form `MkProcSpawn` is in no books.
Response: the
[root](0006-clang-lld-image-bound-root.md) page says so, with the count of
live children as the whole bound of the first release. Test: the step
`run.child` of `userland/nonos_llvm/test/cc-test.steps`.

**R5, minor: a `Kept` run was found only after the fact.** Holds: the
claim alone asked the quarantine. Response: `spawn_measured` asks it again
after the map and before the child is first runnable, and ends the child,
ENOEXEC, on a hold (alloc page, checks page step 12). Test:
`kernel_proofs/src/stage_books/quarantine_tests.rs`.

**R6, minor: the attested parent was a bare pid.** Holds: `attest` takes
any live pid from a broker
([`src/kernel_core/process_spawn/capsule_spawn/attested_parent.rs:49`](../src/kernel_core/process_spawn/capsule_spawn/attested_parent.rs#L49 "attest")),
its comment says pids never recycle while
[`pid_alloc.rs:28`](../src/process/core/table/pid_alloc.rs#L28 "choose_pid")
wraps, and a SpawnWindow parent is waived
([`bound.rs:38`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L38 "SpawnWindow")).
Response: for a staged call the parent must have started by the time the
kernel stamped on the message, as `MkCapsOf` asks
([`rule.rs:50`](../src/syscall/microkernel/caps_of/rule.rs#L50 "started_ms")),
and be owed a reply for the request the broker took last, else EPERM.
The waiver is kept, for a launcher whose own call is served; the trust
left in the installer is stated. Met on the installer page, rule 4.
Test: `kernel_proofs/src/stage_books/parent_class_tests.rs`.
