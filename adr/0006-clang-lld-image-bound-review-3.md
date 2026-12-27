# ADR 0006: the second security review, each finding and where it is met

Part of [ADR 0006](0006-clang-lld-image-bound.md), status accepted
with conditions after the third security review.

The second security review rejected the revision: no escalation of
capabilities was found, but two security claims did not hold, the fix of
F2 rested on a mask with a gap, and the booted steps could not see the
errnos they expected. Each finding was checked again against the code on
main. All hold; one condition carries a correction.

## Claims the review showed false, and what replaces them

| Claim | Now |
|---|---|
| a tool can start a program it built | any FileSystem program could plant what it started (N1); the root is now private ([root](0006-clang-lld-image-bound-root.md)) |
| starting cc-test is the act of the user | not on a self-test image (N6); the tool form is refused to a tool the kernel started (start page) |
| the release catalogue check fails on any tool that does | `check_sealed_caps.py` never reads the registry ([`check_sealed_caps.py:34`](../scripts/check_sealed_caps.py#L34 "capsules.json")); a new check does (start page) |
| the run steps record EACCES | the C library shows ENOEXEC and resends on EINVAL (N3); the routes page states what each step records |

## Findings

**N1, major: every FileSystem holder writes the tool root.** Holds
([`seed.rs:32`](../userland/capsule_vfs/src/store/fdtable/seed.rs#L32 "/tmp"),
[`caller_root.rs:78`](../userland/capsule_vfs/src/server/fs_gate/caller_root.rs#L78 "CallerRoot::Unrooted => true"),
[`Capsule.mk:26`](../userland/capsule_cc_test/Capsule.mk#L26 "/tmp/cc"),
[`local_finish.rs:58`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/local_finish.rs#L58 "record_attested")).
Response: an owned tree per tool, a root per run, and only a tool roots a
process inside it (root page).

**N2, major: the mask hinged on a feature flag.** Holds: the registry
entry is built only with `nonos-capsule-cc-test`
([`lang_tests.rs:83`](../src/userspace/tool_capsules/lang_tests.rs#L83 "nonos-dev-attest")),
and install takes its caps from the sealed manifest
([`preflight.rs:69`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L69 "install_caps")).
Response: the mask keys on the namespace in the seal, with no feature;
LocalSign only for a registered tool or a holder on the built-in list;
`MkLocalSign` refuses a tool namespace (routes page). Correction to the
reach of the first mask: ProcessSpawn cannot be taken from every tool
namespace, since `capsule_js` and `capsule_libc_test` ask for it
([`Capsule.mk:25`](../userland/capsule_js/Capsule.mk#L25 "CAPSULE_OPTIONAL_CAPS"));
it is taken only from a namespace with a tool tree.

**N3, minor: the booted steps cannot see their errnos.** Holds
([`spawn_form.c:114`](../userland/nonos_musl/overlay/src/nonos/spawn_form.c#L114 "EINVAL"),
[`spawn_form.c:119`](../userland/nonos_musl/overlay/src/nonos/spawn_form.c#L119 "ENOEXEC")).
Response: no resend of a tool-form request, with a `reverts.py` entry;
each step states its errno (routes page).

**N5, minor: fail-open edges of the predicates.** Holds
([`local_build.rs:30`](../src/process/core/local_build.rs#L30 "map_or(true"),
[`local_build.rs:43`](../src/process/core/local_build.rs#L43 "file_root")).
Response: `None` is rooted, a missing record is no tool (routes page).

**N6, minor: the self-test starts a tool with no act of the person.**
Holds ([`src/userspace/tool_capsules/run.rs:115`](../src/userspace/tool_capsules/run.rs#L115 "run_embedded_for_kernel")).
Response: `started_by` in the mark; the tool form EPERM for a kernel start.

**N7, minor: a machine tag minted for nothing.** Holds
([`sign.rs:33`](../src/security/local_build/sign.rs#L33 "sign"),
[`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs:39`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs#L39 "verify")).
Response: no tag; the authority and `local_admit` directly (start page).

**N8, minor: 64 children of a tool.** Holds
([`child_bounds.rs:23`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs#L23 "MAX_LIVE_CHILDREN")).
Response: 4 live children, charged to the account of the tool (root page).

**N9, minor: the form word.** Holds
([`src/syscall/microkernel/proc_spawn/call.rs:55`](../src/syscall/microkernel/proc_spawn/call.rs#L55 "from_request"),
[`src/syscall/microkernel/proc_spawn/call.rs:78`](../src/syscall/microkernel/proc_spawn/call.rs#L78 "hold")).
Response: the form word section of the start page.

**Dropped by the merge, N4 and N10.** Met all the same: N4 by the new
check, N10 by the roots of the children (root page).

## The earlier conditions

C-1 is met by the mask with no feature and by no tag at all; its weak test
"`/tmp/cc` holds no trailer" is replaced by the glue of `tool_form_tests.rs`.
C-2 is met by the private root; the dead narrowing at `MkToolRun` is
dropped. C-3 gains the check that reads the registry. C-4 states the
errno each step records. C-5 and C-6 stand.

## Conditions

| Cond. (finding) | Met by | Test |
|---|---|---|
| 1 (N1), a private tool root | root page | `fs_proofs/src/vfs_tool_tree_tests.rs`, `kernel_proofs/src/process/local_build/tool_root_tests.rs`, step `run.plant` |
| 2 (N2), LocalSign only where the mark is written | routes page, the mask | `kernel_proofs/src/process/local_build/mask_tests.rs`, `nonos_dev_image_tests/test_cc_test_unregistered.py` |
| 3 (N5), the predicates | routes page | `kernel_proofs/src/process/local_build/start_rule_tests.rs` |
| 4 (N9), the form word | start page | `kernel_proofs/src/process/local_build/form_word_tests.rs` |
| 5 (N3), the C library | routes page | the tool-form case of `userland/nonos_musl/test/fake` and its `reverts.py` entry; steps `run.root`, `run.line`, `run.routes` |
| 6 (N4), the registry check | start page | a new `check_tool_start_caps.py` under `scripts/` and its planted entry, in release CI; `test_cc_test_dev_caps.py` stays |
| 7 (N7), no tag | start page | `kernel_proofs/src/process/local_build/tool_form_tests.rs` |
| 8 (N6), no unattended start | start page, routes page | step `selftest.mark` |
| 9 (N10), the roots of the children | root page | `tool_root_tests.rs`; step `run.child` |
| 10 (N8), the children of a tool | root page | step `run.child`: a fifth child EAGAIN, an unrelated program still verifies |

Everything the earlier pages list stays: `start_glue_tests.rs`,
`ceiling_tests.rs`, `cap_audit_local_sign.py`, `run.routes` with its
second thread, and the checks of `host.sh` and `patches.sh`.

A check of this revision before the third review found the citations of
`spec.rs` stale and the class of the children of a tool misnamed; both
are fixed, as the
[recheck](0004-spawn-image-staged-in-frames-recheck.md) records (R3, R4).
