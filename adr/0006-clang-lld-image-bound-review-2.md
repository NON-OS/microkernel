# ADR 0006: the review of the revision, each finding and the response

Part of [ADR 0006](0006-clang-lld-image-bound.md), status accepted
with conditions after the third security review. A review of the first
revision returned eight findings on ADR 0006 and one on ADR 0004 (R1 of
the [review](0004-spawn-image-staged-in-frames-review.md) of ADR 0004).
Each was checked against the code on main. All hold; S2 holds with a
correction.

**S1, blocker: only the tool form was closed.** Holds. A tool holding
ProcessSpawn reaches the signed, copy, local and release forms,
`MkCapsuleLoad` and `MkToolRun`, none of which sets or narrows a root or
prints `[TOOL-START]`; the copy form would give a copy of cc-test LocalSign
and ProcessSpawn with no mark. The review leaves out `MkCapsuleLoad`,
open to a holder of ProcessSpawn
([`src/syscall/microkernel/capsule_load/handle.rs:97`](../src/syscall/microkernel/capsule_load/handle.rs#L97 "starts_children")),
which the response covers too. Response: one rule refuses every start
but the tool form to a rooted caller, and the tool form to any caller
without the tool mark ([routes](0006-clang-lld-image-bound-routes.md)).
Tests: `kernel_proofs/src/process/local_build/start_rule_tests.rs`,
`start_glue_tests.rs` beside it, the step `run.routes` of
`userland/nonos_llvm/test/cc-test.steps`.

**S2, major: the correction of F4 was false.** Holds:
[`src/syscall/microkernel/dispatch/process.rs:147`](../src/syscall/microkernel/dispatch/process.rs#L147 "SYS_LOCAL_SIGN")
dispatches `MkLocalSign`. Correction: it is not a second path. The router
match ([`ops4.rs:62`](../src/syscall/dispatch/router/microkernel_ops/ops4.rs#L62 "MkLocalSign"))
hands the number on
([`microkernel_handle.rs:31`](../src/syscall/dispatch/router/microkernel_handle.rs#L31 "dispatch_microkernel_syscall"))
to that match, and both are behind the one capability check of every
call ([`dispatch.rs:42`](../src/syscall/contract/dispatch.rs#L42 "resolve")).
Neither has a feature gate. Response: the correction withdrawn on the
[review](0006-clang-lld-image-bound-review.md) page, the chain stated on
the routes page, and the refusal of a rooted caller placed in the handler,
which both matches reach.

**S3, major: a thread of a tool carried no mark.** Holds
([`inherit`](../src/process/core/local_build.rs#L65 "inherit"),
[`child.rs:40`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs#L40 "current_pid")).
Response: `inherit` copies the tool mark, and the rule keys on the root,
which `inherit` already copies (routes page). Test: a second thread in the
step `run.routes`.

**S4, major: no rust-lld link fits the spawn class.** Holds: a start by
rustc-test is ProcessSpawn without SpawnBroker, held to 16 MiB
([bounds](0004-spawn-image-staged-in-frames-bounds.md)), and rust-lld is
lld with LLVM linked statically. Response: the link runs in the process
of rustc-test through a hook in the linker run of rustc, answered by lld
linked in ([cargo](0006-clang-lld-image-bound-cargo.md), patch 0003).
Tests: the new check of `userland/nonos_rustc/test/host.sh` and
`patches.sh` beside it.

**S5, major: cargo starts rustc outside the `Executor`.** Holds, read in
the pinned source: `-vV`, the `--print` probes and `--crate-type`
(cargo page, table). Response: patch 0002 answers each in the process and
refuses any other; the table lists every process cargo and rustc start
in the build. Tests: as S4.

**S6, major: a dying entry under a pid used again.** Holds; it is ADR
0004 R1. Response: entries keyed by a token, the pid cleared at `orphan`
([teardown](0004-spawn-image-staged-in-frames-teardown.md)). Test:
`kernel_proofs/src/stage_books/reuse_tests.rs`.

**S7, minor: a tool starts without `MkToolRun` too.** Holds
([`src/userspace/tool_capsules/run.rs:115`](../src/userspace/tool_capsules/run.rs#L115 "run_embedded_for_kernel")).
Response: the mark and the root are written by install from the spec
`spawn_with_args` builds, which both paths take, and the two bits are
masked out of a tool program started any other way (routes page). Test:
the step `selftest.mark`.

**S8, minor: the pack outside the root.** Holds: the root is enforced per
pid ([`file_root.rs:37`](../src/syscall/microkernel/process/file_root.rs#L37 "sys_file_root")).
Response: the pack stays in the image and is unpacked inside `/tmp/rustc`;
a move out of the image sets its place inside the root in this record
first ([rustc](0006-clang-lld-image-bound-rustc.md), consequences).
