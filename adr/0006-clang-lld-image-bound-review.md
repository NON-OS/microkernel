# ADR 0006: the security review, each finding and where the design meets it

Part of [ADR 0006](0006-clang-lld-image-bound.md), status accepted
with conditions after the third security review.

The review rejected both pages: the cc-test part under five conditions,
the rustc-test part outright. Each finding was checked again against the
code on main. All hold; two statements of the review are corrected
below, with the file and line that hold instead. A third correction the
first revision made, to the dispatch of `MkLocalSign`, was itself wrong
and is withdrawn ([second review](0006-clang-lld-image-bound-review-2.md), S2).

## Findings

**F1, critical: cargo as a child can never start build scripts.** Holds.
A local child is held to
[`LOCAL_CEILING`](../src/security/local_build/rules_admit.rs#L39 "LOCAL_CEILING"),
the assert at
[`rules_admit.rs:43`](../src/security/local_build/rules_admit.rs#L43 "assert")
keeps LocalSign and ProcessSpawn out of it,
[`sign`](../src/security/local_build/sign.rs#L43 "ScarceCapability")
refuses a tag beyond it, and a local build cannot call `MkToolRun`
([`src/syscall/microkernel/tool_run.rs:59`](../src/syscall/microkernel/tool_run.rs#L59 "current_is_local_build")).
Response: the rustc part is redesigned with cargo in the process of
rustc-test ([rustc](0006-clang-lld-image-bound-rustc.md)).

**F2, major: a tag made by a tool is the tag the user makes, and
lasts.** Holds: one domain
([`trailer.rs:30`](../src/security/local_build/trailer.rs#L30 "TAG_DOMAIN")),
a context of digest, caps and epoch alone
([`trailer.rs:35`](../src/security/local_build/trailer.rs#L35 "context")),
one machine key ([`identity.rs:45`](../src/security/local_build/identity.rs#L45 "derive_for_kernel")),
bound to PCR 9 among others
([`pcrs.rs:24`](../src/security/tpm/machine_key/pcrs.rs#L24 "BOUND_PCRS")).
Response: form (a), no tag leaves the kernel, and `MkLocalSign` refuses a
tool ([start](0006-clang-lld-image-bound-start.md)).

**F3, major: the file root was held in the C library alone.** Holds
([`src/userspace/tool_capsules/spec.rs:122`](../src/userspace/tool_capsules/spec.rs#L122 "spawn_verified"),
[`local_build.rs:43`](../src/process/core/local_build.rs#L43 "file_root"),
[`rules_path.rs:83`](../src/security/local_build/rules_path.rs#L83 "asked")).
Response: a root per tool, narrowed and set by the kernel, with the tool
mark, on every start of the tool (routes page).

**F4, major: the manifest bits alone grant nothing.** Holds
([`lang_tests.rs:91`](../src/userspace/tool_capsules/lang_tests.rs#L91 "SANDBOX_CAPS"),
[`src/userspace/tool_capsules/spec.rs:88`](../src/userspace/tool_capsules/spec.rs#L88 "SANDBOX_CAPS")).
The dispatch of `MkLocalSign` is at
[`src/syscall/microkernel/dispatch/process.rs:147`](../src/syscall/microkernel/dispatch/process.rs#L147 "SYS_LOCAL_SIGN"),
as the review says, behind the router match
[`ops4.rs:62`](../src/syscall/dispatch/router/microkernel_ops/ops4.rs#L62 "MkLocalSign"),
with no feature gate on either, gated by
[`mk_trust.rs:30`](../src/syscall/contract/cap_table/mk_trust.rs#L30 "MkLocalSign")
alone (routes page). Response: the registry constant gated by
`nonos-dev-attest`, and the release catalogue check.

**F5, minor: consent is broader than the first version said.** Holds
([`local.rs:34`](../src/security/dev_roots/local.rs#L34 "grant_local_root"),
[`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs:59`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs#L59 "Developer")).
Correction: the review expects `NotLocalBuild` as EPERM; it is EACCES
([`src/syscall/microkernel/proc_spawn/errno.rs:43`](../src/syscall/microkernel/proc_spawn/errno.rs#L43 "NotLocalBuild"),
[`src/syscall/microkernel/proc_spawn/errno.rs:45`](../src/syscall/microkernel/proc_spawn/errno.rs#L45 "ERRNO_ACCES")),
and the tests here expect EACCES. Response: the consent stated plainly,
and a serial line per tool start.

**F6, minor: confused deputy, and LocalSign overloaded.** Holds
([`bound.rs:25`](../src/userspace/tool_capsules/bound.rs#L25 "check"),
[`install_status.rs:25`](../src/syscall/caps/checks/install_status.rs#L25 "LocalSign"),
[`app_install_detail.rs:49`](../src/syscall/microkernel/app_install_detail.rs#L49 "can_local_sign"),
[`mk_trust.rs:48`](../src/syscall/contract/cap_table/mk_trust.rs#L48 "A holder of LocalSign")).
The paths the Terminal passes can no longer move the tool: its root is
fixed. Correction to the part the review checked as correct: the caller
check of `MkLocalSign` is
[`within_own_authority`](../src/syscall/microkernel/local_image.rs#L67 "within_own_authority"),
at line 67 and not at lines 51 to 56 of that file.

## Conditions

| Cond. (finding) | Met by | Test |
|---|---|---|
| 1 (F2), no tool tag in user space | form (a): the tool form tags and proves in the kernel; `MkLocalSign` refuses a rooted caller; every other start route refused to a tool (routes page) | `kernel_proofs/src/process/local_build/tool_form_tests.rs`, `capsule_spawn_proof/src/local_build/tool_sign.rs`, the tests of the routes page |
| 2 (F3), root at `MkToolRun` | a fixed root per tool, narrowed by the caller; a child outside it `FileRoot`, EINVAL | `kernel_proofs/src/process/local_build/tool_root_tests.rs`, step `run.root` of `userland/nonos_llvm/test/cc-test.steps` |
| 3 (F4), registry constant | `tool_start_caps()` gated by `nonos-dev-attest` | `nonos_dev_image_tests/test_cc_test_dev_caps.py`, a planted entry for `scripts/check_sealed_caps.py` |
| 4 (F5), a line per start | `[TOOL-START]`; not enrolled is EACCES | step `run.line` of the steps file |
| 5 (F6), holders and comment | the holder list and the new comment text (start page) | `cap_audit_local_sign.py`, beside `scripts/cap_audit.py` |
| 6 (F1), rustc redesign | cargo, its rustc probes and the link in the process; rustc-test starts every build script; ceiling and assert unchanged | `kernel_proofs/src/process/local_build/ceiling_tests.rs`, a check in `userland/nonos_rustc/test/host.sh` |

The three tests the review asks for under condition 1 are written for
form (b): a tool tag given to `nonos dev run`, to another pid, or after a
reboot. Under form (a) no tool tag exists to give. Their place is taken by
the proof that none can exist: the tool form copies nothing to user
memory, `MkLocalSign` answers a tool EPERM, and `/tmp/cc` holds no trailer
after a run.

## The questions of the first version

1. A test tool may hold LocalSign on a development image alone, and then
   only to start, never to mint: cc-test and rustc-test, under the
   conditions above.
2. No tag binds more than `LOCAL_CEILING` and the caps of the caller;
   that bound is not loosened.
3. A tool start is told apart by the `[TOOL-START]` line, and no tag a
   tool could make exists outside the kernel.
