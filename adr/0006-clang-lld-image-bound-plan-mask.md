# ADR 0006, plan: the mask of the install words

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Unit
4b, trust path, built in the files this page cites by line; its files,
tests and reverts are on the [mask tests](0006-clang-lld-image-bound-plan-mask-tests.md)
page. Built is not booted: every answer below is a host test or a
prediction. Unit 5, the registry entry, is on its own
[page](0006-clang-lld-image-bound-plan-entry.md).

## Unit 4b: the mask, `tool_namespace` and the `MkLocalSign` refusals

[`install_caps`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs#L40 "install_caps")
writes three words: the installed caps
([`install_caps.rs:59`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs#L59 "install_spawn")),
the grant bound
([`install_caps.rs:61`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs#L61 "caps_envelope")),
and the declared word
([`install_caps.rs:63`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs#L63 "declare")).
A grant gives any bit inside the bound
([`grant_rule.rs:40`](../src/syscall/microkernel/capability/grant_rule.rs#L40 "grant_decision")),
so a mask of the installed caps alone would let an Admin holder grant a
masked bit back.

**The mask.** [`sign_mask::cleared(kind, tool, tool_namespace, tree)`](../src/security/local_build/sign_mask.rs#L46 "cleared"),
pure, answers the bits to clear: without nonos-dev-attest, both for any
tool namespace ([release mask](0006-clang-lld-image-bound-plan-release-mask.md));
else none for `tool` `Some(Caller)`, LocalSign unless a holder kind is
given outside a tool namespace, and ProcessSpawn for a namespace with a
tool tree. A tool the kernel starts keeps neither. No holder site is of a
tool namespace, so that clause takes LocalSign from no holder. The first argument
is named `kind`: the source pin of unit 4a counts a line that begins
`holder:` as a site. At the top of `install_caps`, before the workbench
rule, every word is one of
[`sign_mask::words`](../src/security/local_build/sign_mask.rs#L82 "words"),
the one arithmetic of the three, which the proof crate mounts and tests
and the Kani harness proves, so no copy of it exists: both the caps and
the envelope lose the cleared bits
([`sign_mask.rs:90`](../src/security/local_build/sign_mask.rs#L90 "caps & !clear")),
then `spawn_word`, then the profile. `spawn_word` and the profile only
clear bits, so no word holds a cleared bit and no grant gives one back.
`install_caps` reads no input again after the call
([`install_caps.rs:58`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs#L58 "words")) and returns
the bits taken. Each bit taken writes one line,
`[CAP-DENY] install: pid=P loses LocalSign`, by
[`deny_lines`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs#L74 "deny_lines"), which each caller
calls after its last fallible step, just before the queue
([`install.rs:137`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L137 "deny_lines"),
[`copy.rs:113`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/copy.rs#L113 "deny_lines"),
[`local_finish.rs:55`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/local_finish.rs#L55 "deny_lines")),
so a spawn refused at any step writes none. It runs with no feature.

**Where the mask learns its inputs.** Not from the process record:
`install_caps` runs at
[`install.rs:115`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L115 "install_caps"),
before the record is written and the pid queued. It takes a
[`MaskIn`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs#L33 "MaskIn"),
built by each caller: `install.rs` from `params.start` (the holder as
`Option<&LocalSignHolder>`, `ToolStart`) and `params.gate`, through
[`InstallParams::mask`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/params.rs#L63 "mask"),
since `install.rs` is 142 lines and may not grow; `copy.rs`
([`copy.rs:90`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/copy.rs#L90 "MaskIn"))
from its params, `tool_namespace` and `tree` each by name, with no
holder and no tool; `local_finish.rs`
([`local_finish.rs:34`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/local_finish.rs#L34 "MaskIn"))
with none of the four. The holder field takes the token, not its kind, so
a caller with no token can pass only `None` (sign page); `install_caps`
alone reads the kind off it for `cleared`
([`install_caps.rs:54`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs#L54 "kind")).

**The writer of `tool_namespace`, on every install path.** True when the
signed namespace begins with
[`systems.nonos.tool.`](../src/security/local_build/sign_mask.rs#L29 "TOOL_PREFIX");
`inherit` copies it to a thread
([`pcb_hold.rs:80`](../src/process/core/pcb_hold.rs#L80 "tool_namespace")),
and its one writer is
[`set_tool_namespace`](../src/process/core/pcb_hold.rs#L85 "set_tool_namespace"),
which each install path reaches through
[`mark_tool_namespace`](../src/process/core/tool_mark.rs#L77 "mark_tool_namespace").

- Every verified spawn, which is the signed form, `MkCapsuleLoad`, the
  registry entry and every baked capsule: `preflight` reads the namespace
  ([`preflight.rs:79`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L79 "namespace_str"))
  and sets `tool_namespace` in `Preflighted`, beside the tree of unit 3
  ([`preflight.rs:101`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L101 "is_tool_namespace"));
  [`record`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflighted.rs#L68 "mark_tool_namespace")
  writes it into `LocalHold` before the queue, and into the
  [`Admitted`](../src/kernel_core/process_spawn/capsule_spawn/admitted_copies/mod.rs#L45 "tool_namespace")
  record of the program, with whether its namespace has a tool tree, so a
  copy is masked as its program is.
- A copy, the program re-running itself: `CopyParams` takes both from
  that `Admitted` record
  ([`copy_child.rs:79`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs#L79 "tool_namespace")),
  and `copy.rs` writes it before the queue
  ([`copy.rs:107`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/copy.rs#L107 "mark_tool_namespace")).
- A local build has no signed namespace
  ([`local_finish.rs:45`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/local_finish.rs#L45 "no namespace")):
  `local_finish.rs` writes false before the queue
  ([`local_finish.rs:52`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/local_finish.rs#L52 "mark_tool_namespace")),
  and the child is rooted, which `sys_local_sign` refuses on its own.

[`sys_local_sign`](../src/syscall/microkernel/local_sign.rs#L27 "sys_local_sign")
refuses, EPERM
([`local_sign.rs:28`](../src/syscall/microkernel/local_sign.rs#L28 "refused")),
before [`digest_in`](../src/syscall/microkernel/local_sign.rs#L31 "digest_in"),
a caller with no pid, or whose process, `current_process_id`, is
`rooted` or carries `tool_namespace`
([`local_sign.rs:58`](../src/syscall/microkernel/local_sign.rs#L58 "refused")).
A pid with no live record reads as both: rooted, and of a tool namespace
([`tool_mark.rs:70`](../src/process/core/tool_mark.rs#L70 "tool_namespace")).
The comment of
[`mk_trust.rs:48`](../src/syscall/contract/cap_table/mk_trust.rs#L48 "A holder of LocalSign")
is restated as the start page gives it.

**A call of a cleared bit.** The declared word is the line a native call
may not cross
([`verdict.rs:44`](../src/syscall/contract/deny/verdict.rs#L44 "verdict")):
a process with a manifest, or a local build, that calls `MkLocalSign` or
`MkProcSpawn` with the bit masked away is ended, `[CAP-KILL]`, as for any
call outside what it declared, and gets no errno. The Linux personality
and a process with no declared word get EPERM. So a rooted child of
spawn_proof is ended by its `MkLocalSign` before the handler runs, and
the step `selftest.mark` of unit 7 meets the same end for a tool the
kernel started; `tool_sign.rs` takes EPERM, or that end alone, status
128 and SIGSYS, before an answer, as a refusal, and any other exit or end
as a failure.
