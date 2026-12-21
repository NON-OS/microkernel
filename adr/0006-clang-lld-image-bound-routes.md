# ADR 0006: every start a tool can make, the tool mark and the mask

Part of [ADR 0006](0006-clang-lld-image-bound.md), status accepted
with conditions after the third security review. It closes every start
route of a tool, beyond the tool form of the [start](0006-clang-lld-image-bound-start.md) page.

## The routes a holder of ProcessSpawn reaches today

- The signed form: [`spawn_child`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs#L33 "spawn_child")
  sets no file root.
- The copy form ([`copy.rs:28`](../src/syscall/microkernel/proc_spawn/copy.rs#L28 "copy")):
  a copy is installed without the mark or the root of its parent
  ([`copy.rs:18`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/copy.rs#L18 "without its mark or file root")),
  with the installed caps of its program
  ([`admit_copy`](../src/kernel_core/process_spawn/capsule_spawn/admitted_copies/copy_rule.rs#L65 "admit_copy")).
  cc-test is of the namespace `systems.nonos.tool.cc-test`
  ([`Capsule.mk:22`](../userland/capsule_cc_test/Capsule.mk#L22 "CAPSULE_NAMESPACE")),
  proved ([`preflight.rs:82`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L82 "Enrolled"))
  and its copies recorded
  ([`preflighted.rs:69`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflighted.rs#L69 "proved")).
- The local and release forms
  ([`local.rs:31`](../src/syscall/microkernel/proc_spawn/local.rs#L31 "local"),
  [`local.rs:37`](../src/syscall/microkernel/proc_spawn/local.rs#L37 "release")).
- `MkCapsuleLoad` ([`handle.rs:88`](../src/syscall/microkernel/capsule_load/handle.rs#L88 "starts_children"))
  and `MkToolRun`
  ([`tool_run.rs:48`](../src/syscall/microkernel/tool_run.rs#L48 "current_is_local_build")).

Today no rooted process holds ProcessSpawn
([`rules_admit.rs:43`](../src/security/local_build/rules_admit.rs#L43 "assert")).
A tool is the first, so each route has to answer it.

## The predicates (condition 3)

[`file_root`](../src/process/core/local_build.rs#L43 "file_root")
answers `None` for a pid that is missing, a zombie or terminated, and
`is_local_build` reads a missing record as held
([`local_build.rs:30`](../src/process/core/local_build.rs#L30 "map_or(true")).
Both new predicates fail closed, and a group exit racing a call reads as
the stricter answer:

- `rooted(pid)` is `file_root(pid) != Some(None)`: `None` counts as rooted.
- `tool(pid)` is the tool mark of a live record; a missing, zombie or
  terminated record reads false.

`start_rule::admits(form, rooted, tool, started_by)`, one pure function
in `src/security/local_build/`, decides every start:

| Start | Rooted, tool, started by a caller | Rooted, tool, started by the kernel | Rooted, no mark | Not rooted |
|---|---|---|---|---|
| tool form | admitted, under the start page | EPERM | EPERM | EPERM |
| signed, copy, local and release forms | EPERM | EPERM | EPERM | as today |
| `MkCapsuleLoad`, `MkToolRun` | EPERM | EPERM | EPERM | as today |

Each refusal writes one `[CAP-DENY] start: pid=P form=F` line. The call is
made in `sys_proc_spawn` once the form is read, before any hold or copy
(start page), in `starts_children` and beside the check of `tool_run.rs:44`.

## The mark and the mask (condition 2)

The tool mark, a flag of the process control block beside `local_build`,
and `started_by`, caller or kernel, are written by install from a field
`tool_root` of the spec
[`spawn_with_args`](../src/userspace/tool_capsules/spec.rs#L100 "spawn_with_args")
builds, before the pid is queued, and never cleared.
[`inherit`](../src/process/core/local_build.rs#L65 "inherit") copies both
to a thread, with the root.

The mask keys on the namespace the seal of the manifest carries, with no
feature flag. Install records a flag `tool_namespace` when the namespace
begins with `systems.nonos.tool.`; `inherit` copies it. Then, in the
function that makes the install caps:

- LocalSign is installed only for a spec with `tool_root` (a registered
  tool) or a built-in holder, with no feature: the install role of the
  Linux personality, the Terminal and spawn_proof (start page). A spec
  is built per call
  ([`role_spawn.rs:48`](../src/userspace/capsule_linux/role_spawn.rs#L48 "CapsuleSpecVerified"))
  from a `const` role
  ([`roles.rs:35`](../src/userspace/capsule_linux/roles.rs#L35 "INSTALL")),
  so neither its address nor its name is an identity. The holder is a
  `LocalSignHolder`, a kernel type with no public constructor, passed
  beside the spec and never in it: one function per holder makes it,
  visible only to the module of its spawn call (for Linux, the call that
  spawns `INSTALL`, not the role), so no spec, name or manifest carries it
  (T4 of the [fourth review](0006-clang-lld-image-bound-review-4.md)).
  Any other program loses the bit, with a `[CAP-DENY]` line. A copy
  installs from the caps recorded for its program
  ([`admit_copy`](../src/kernel_core/process_spawn/capsule_spawn/admitted_copies/copy_rule.rs#L65 "admit_copy"))
  through the same masked function with no holder: no LocalSign.
- ProcessSpawn is removed from a program of a namespace with a tool tree
  ([root](0006-clang-lld-image-bound-root.md)) started with no `tool_root`.
  Other tool namespaces keep it as their manifest grants it: `capsule_js`
  asks it for `os.exec`
  ([`Capsule.mk:25`](../userland/capsule_js/Capsule.mk#L25 "CAPSULE_OPTIONAL_CAPS")).

[`sys_local_sign`](../src/syscall/microkernel/local_sign.rs#L27 "sys_local_sign")
refuses EPERM, before it hashes, a caller that is rooted, that carries
`tool_namespace`, or that has no live record. The number reaches it by
one chain behind the one capability check of every call
([`dispatch.rs:42`](../src/syscall/contract/dispatch.rs#L42 "resolve"),
[`src/syscall/microkernel/dispatch/process.rs:147`](../src/syscall/microkernel/dispatch/process.rs#L147 "SYS_LOCAL_SIGN")).

## What each booted step records (condition 5)

`posix_spawn` maps a kernel EACCES to ENOEXEC
([`spawn_form.c:119`](../userland/nonos_musl/overlay/src/nonos/spawn_form.c#L119 "ENOEXEC"))
and resends a request with routes and no routes on EINVAL
([`spawn_form.c:114`](../userland/nonos_musl/overlay/src/nonos/spawn_form.c#L114 "EINVAL")),
which would strip `TOOL_FORM`. The C library never resends a tool-form
request, with a `reverts.py` entry, caught by `userland/nonos_musl/test/fake`,
that restores the resend. The EACCES to ENOEXEC mapping stays. So `run.root` records EINVAL; `run.line`, with the local
root not enrolled, records ENOEXEC, and the serial log holds the EACCES
refusal; `run.routes` makes each call raw and records EPERM; each step
leaves exactly one `[CAP-DENY]` line.

## Tests

| New test | What it proves |
|---|---|
| `kernel_proofs/src/process/local_build/start_rule_tests.rs` | Kani over `file_root` in `None`, `Some(None)`, `Some(Some)`, the mark absent, false or true, `started_by` and every form: only `Some(Some)`, mark true, a caller start and the tool form is admitted |
| `kernel_proofs/src/process/local_build/start_glue_tests.rs` | glue: `admits` before any hold in each form, in `starts_children` and `sys_tool_run`; mark and `started_by` written only by install; `inherit` copies them and `tool_namespace`; the rooted check present in `data/read.rs`, `import_read.rs` and `stat.rs` |
| `kernel_proofs/src/process/local_build/mask_tests.rs` | Kani over the install caps: LocalSign only with `tool_root` or a `LocalSignHolder`, for every namespace, with no feature; a spec with every field of the install role, `app.linux.install` or the name of the Terminal, passed with no holder, loses LocalSign; a copy of a holder loses it; glue: `LocalSignHolder` is made only at the three spawn calls |
| a step `run.routes` of `userland/nonos_llvm/test/cc-test.steps` | booted: the six routes, then a second thread calling `MkLocalSign`, each EPERM with one line; then `MkDataRead` from the tool, EPERM |
| `nonos_dev_image_tests/test_cc_test_unregistered.py` | booted, on a development image built without `nonos-capsule-cc-test`: the Terminal starts a dev-sealed cc-test by the signed form; it holds neither bit 33 nor bit 44, and `MkLocalSign` is EPERM |
| `userland/nonos_musl/test/fake`, a tool-form case and its `reverts.py` entry | a tool-form request refused EINVAL is not resent |
