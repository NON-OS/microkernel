# ADR 0006: every start a tool can make, and the tool mark

Part of [ADR 0006](0006-clang-lld-image-bound.md), status proposed,
revised after security review, for a second review. It closes every
start route of a tool, not only the tool form of the
[start](0006-clang-lld-image-bound-start.md) page.

## The routes a holder of ProcessSpawn reaches today

- The signed form of `MkProcSpawn`: [`spawn_child`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs#L31 "spawn_child")
  sets no file root, so its child has the whole store.
- The copy form ([`copy.rs:28`](../src/syscall/microkernel/proc_spawn/copy.rs#L28 "copy")):
  a copy is installed without the mark or the root of its parent
  ([`copy.rs:18`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/copy.rs#L18 "without its mark or file root")),
  with the installed caps of its program inside the parent
  ([`admit_copy`](../src/kernel_core/process_spawn/capsule_spawn/admitted_copies/copy_rule.rs#L65 "admit_copy")).
  cc-test is of the namespace `systems.nonos`
  ([`Capsule.mk:22`](../userland/capsule_cc_test/Capsule.mk#L22 "CAPSULE_NAMESPACE")),
  so it is proved ([`preflight.rs:82`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L82 "Enrolled"))
  and its copies recorded
  ([`preflighted.rs:73`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflighted.rs#L73 "proved")).
  A copy of cc-test would hold LocalSign and ProcessSpawn with no root.
- The local and release forms
  ([`local.rs:33`](../src/syscall/microkernel/proc_spawn/local.rs#L33 "local"),
  [`local.rs:39`](../src/syscall/microkernel/proc_spawn/local.rs#L39 "release")),
  with a trailer made by someone else.
- `MkCapsuleLoad`, open to a holder of ProcessSpawn
  ([`handle.rs:88`](../src/syscall/microkernel/capsule_load/handle.rs#L88 "starts_children")).
- `MkToolRun`, which refuses a local build alone
  ([`tool_run.rs:44`](../src/syscall/microkernel/tool_run.rs#L44 "current_is_local_build"))
  and bounds the caps alone ([`bound.rs:25`](../src/userspace/tool_capsules/bound.rs#L25 "check")),
  so a tool with no root of its own runs with the whole store.

Today no rooted process holds ProcessSpawn
([`rules_admit.rs:43`](../src/security/local_build/rules_admit.rs#L43 "assert")),
so none of these is open to one. A tool is the first rooted process that
does, so each route has to answer it.

## The rule

A caller is rooted when its file root is not the whole store
([`local_build.rs:43`](../src/process/core/local_build.rs#L43 "file_root")).
One pure function, `start_rule::admits(form, rooted, tool)` in
`src/security/local_build/`, decides every start:

| Start | Rooted, tool mark | Rooted, no mark | Not rooted |
|---|---|---|---|
| tool form of `MkProcSpawn` | admitted, under the start page | EPERM | EPERM |
| signed, copy, local and release forms | EPERM | EPERM | as today |
| `MkCapsuleLoad` | EPERM | EPERM | as today |
| `MkToolRun` | EPERM | EPERM | as today |

Each refusal writes `[CAP-DENY] start: rooted pid=P form=F`. The call is
made in `sys_proc_spawn` once the form is read
([`mod.rs:56`](../src/syscall/microkernel/proc_spawn/mod.rs#L56 "RELEASE_FORM")),
before any hold or copy, in `starts_children` and beside the check of
`tool_run.rs:44`, so a refusal costs no frame (ADR 0004, stage last).
The routes are refused rather than narrowed: a tool needs only the tool
form, and every other route would start a program with no `[TOOL-START]`
line. So every start a tool makes prints that line, or is refused.

## The tool mark

A flag `tool` of the process control block beside `local_build`, written
with the root before the pid is queued, as
[`mark_local_build`](../src/process/core/local_build.rs#L54 "mark_local_build")
writes its own, and never cleared. It is written by install from a new
field `tool_root` of the spec that
[`spawn_with_args`](../src/userspace/tool_capsules/spec.rs#L86 "spawn_with_args")
builds from the registry entry, not by the handler of `MkToolRun`. Both
ways an embedded tool starts pass through it: `MkToolRun`
([`run.rs:50`](../src/userspace/tool_capsules/run.rs#L50 "spawn")) and
the boot self-test of `nonos-tool-selftest`
([`run.rs:81`](../src/userspace/tool_capsules/run.rs#L81 "run_embedded_for_kernel")),
whose spawner is the kernel, so the root is that of the registry.

A program of a tool namespace that starts any other way, for example a
signed copy of cc-test in the store started by the Terminal, gets no mark:
preflight takes LocalSign and ProcessSpawn out of its install caps when
the spec has no `tool_root` and the manifest namespace is one a registry
entry names a root for, with a `[CAP-DENY]` line. The two bits reach a
process only where the mark is written.

## Threads

Every thread has its own control block and pid
([`child.rs:37`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs#L37 "current_pid")).
[`inherit`](../src/process/core/local_build.rs#L65 "inherit") copies the
local-build mark, the root and the peer list to a thread before it is
published; it copies the tool mark too. A second thread of a tool is
rooted and marked, so the rule and `MkLocalSign` refuse it as they refuse
the first.

## `MkLocalSign`

It refuses a rooted caller, EPERM with a `[CAP-DENY]` line, before it
hashes, in [`sys_local_sign`](../src/syscall/microkernel/local_sign.rs#L25 "sys_local_sign").
The number reaches that handler by one chain: the capability check of
every call ([`dispatch.rs:42`](../src/syscall/contract/dispatch.rs#L42 "resolve")),
which for this number is
[`mk_trust.rs:34`](../src/syscall/contract/cap_table/mk_trust.rs#L34 "MkLocalSign"),
then the match of the router
([`ops4.rs:62`](../src/syscall/dispatch/router/microkernel_ops/ops4.rs#L62 "MkLocalSign")),
[`microkernel_handle.rs:31`](../src/syscall/dispatch/router/microkernel_handle.rs#L31 "dispatch_microkernel_syscall"),
and the match of the dispatcher
([`process.rs:150`](../src/syscall/microkernel/dispatch/process.rs#L150 "SYS_LOCAL_SIGN")).
Neither match has a feature gate. A check in the handler holds on either.

## Tests

| New test | What it proves |
|---|---|
| `kernel_proofs/src/process/local_build/start_rule_tests.rs` | Kani: over every form, rooted and mark, only the tool form with both is admitted |
| `kernel_proofs/src/process/local_build/start_glue_tests.rs` | glue: `admits` before any hold in each of the five forms, in `starts_children` and in `sys_tool_run`; the mark written only by install from `tool_root`; `inherit` copies it; the preflight mask |
| a step `run.routes` of `userland/nonos_llvm/test/cc-test.steps` | booted: cc-test tries the signed form, a copy of itself, the local form with a trailer the Terminal made, the release form, `MkCapsuleLoad` and `MkToolRun` of `tool.tokei`: each EPERM with its line; a second thread: `MkLocalSign` EPERM |
| a step `selftest.mark` of the same file, on an image with `nonos-tool-selftest` | booted: cc-test started by the self-test carries the mark: `MkLocalSign` EPERM |
