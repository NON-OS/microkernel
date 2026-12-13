# ADR 0006, plan: the mask of the install words

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Design
only; nothing here is built. Unit 4b, trust path. Unit 5, the registry
entry, is on its own [page](0006-clang-lld-image-bound-plan-entry.md).

## Unit 4b: the mask, `tool_namespace` and the `MkLocalSign` refusals

[`install_caps`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs#L27 "install_caps")
writes three words: the installed caps
([`install_caps.rs:39`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs#L39 "install_spawn")),
the grant bound
([`install_caps.rs:45`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs#L45 "caps_envelope")),
and the declared word
([`install_caps.rs:47`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs#L47 "declare")).
A grant gives any bit inside the bound
([`grant_rule.rs:40`](../src/syscall/microkernel/capability/grant_rule.rs#L40 "grant_decision")),
so a mask of the installed caps alone would let an Admin holder grant a
masked bit back.

**The mask.** `sign_mask::cleared(holder, tool, tool_namespace, tree)`,
pure, in a new `sign_mask.rs` under `src/security/local_build/`, answers
the bits to clear: LocalSign unless a holder kind is given or `tool` is
`Some(Caller)`; ProcessSpawn for a namespace with a tool tree unless
`tool` is `Some(Caller)`. A tool the kernel starts keeps neither. At the
top of `install_caps`, before the workbench rule
([`install_caps.rs:36`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs#L36 "spawn_word")),
both the caps and the envelope lose the cleared bits. `spawn_word` and the
profile trim only clear bits, so none of the three words holds a cleared
bit, and no grant can give one. Each bit cleared writes one `[CAP-DENY]`
line. It runs with no feature.

**Where the mask learns its inputs.** Not from the process record:
`install_caps` runs at
[`install.rs:115`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L115 "install_caps"),
before the record is written and the pid queued. It takes a `MaskIn`
argument, built by each caller: `install.rs` from `params.start` (the
holder as `Option<&LocalSignHolder>`, `ToolStart`) and `params.gate`;
`copy.rs`
([`copy.rs:83`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/copy.rs#L83 "install_caps"))
from its params, with no holder and no tool; `local_finish.rs`
([`local_finish.rs:32`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/local_finish.rs#L32 "install_caps"))
with none of the four. The holder field takes the token, not its kind, so
a caller with no token can pass only `None` (sign page); `install_caps`
alone reads the kind off it for `cleared`.

**The writer of `tool_namespace`, on every install path.** True when the
signed namespace begins with `systems.nonos.tool.`; `inherit` copies it.

- Every verified spawn, which is the signed form, `MkCapsuleLoad`, the
  registry entry and every baked capsule: `preflight` reads the namespace
  ([`preflight.rs:79`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L79 "namespace_str"))
  and sets `tool_namespace` in `Preflighted`, beside the tree of unit 3;
  [`record`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflighted.rs#L59 "record")
  writes it into `LocalHold` before the queue, and into the
  [`Admitted`](../src/kernel_core/process_spawn/capsule_spawn/admitted_copies/mod.rs#L37 "Admitted")
  record of the program.
- A copy, the program re-running itself: `CopyParams` takes it from that
  `Admitted` record
  ([`copy_child.rs:78`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs#L78 "namespace_hash")),
  and `copy.rs` writes it before the queue
  ([`copy.rs:99`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/copy.rs#L99 "add_to_run_queue")).
- A local build has no signed namespace
  ([`local_finish.rs:42`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/local_finish.rs#L42 "no namespace")):
  `local_finish.rs` writes false before the queue, and the child is
  rooted, which `sys_local_sign` refuses on its own.

[`sys_local_sign`](../src/syscall/microkernel/local_sign.rs#L25 "sys_local_sign")
refuses, EPERM, before
[`digest_in`](../src/syscall/microkernel/local_sign.rs#L26 "digest_in"),
a caller that is `rooted`, carries `tool_namespace`, or has no live
record. The comment of
[`mk_trust.rs:52`](../src/syscall/contract/cap_table/mk_trust.rs#L52 "alone holds LocalSign")
is restated as the start page gives it.

- Files: `sign_mask.rs` (new), `install_caps.rs`, `install.rs`, `copy.rs`,
  `local_finish.rs`, `preflight.rs`, `preflighted.rs`,
  `admitted_copies/mod.rs`, `copy_child.rs`, `pcb_hold.rs`,
  `tool_mark.rs`, `local_sign.rs`, `mk_trust.rs`,
  `tool_sign.rs` (new) under `userland/capsule_spawn_proof/src/local_build/`
  and its `mod.rs`, the proofs. `preflight.rs` (101 lines) and `copy.rs`
  (101) are split if they pass 125.
- Tests that fail on main, in `userland/kernel_proofs/src/process/local_build/`:
  - `mask_tests.rs` (Kani over the mask and the word arithmetic of
    `install_caps`, for every caps, envelope, member grants, holder,
    tool, namespace and tree: LocalSign in none of the three words without
    a holder or a Caller start; ProcessSpawn in none of them for a tree
    namespace without a Caller start; `grant_decision` over the bound
    refuses each cleared bit; a spec with every field of the install
    role, `app.linux.install` or the name of the Terminal, with no
    holder, loses LocalSign); its glue part: the mask applied to the caps
    and the envelope before `spawn_word`; `install_caps` reads no record;
    each of its three callers passes a `MaskIn`, `copy.rs` and
    `local_finish.rs` with holder `None` and tool `None`; `cleared` called
    only in `install_caps`;
  - `tool_namespace_tests.rs`: the prefix rule; glue: `record`,
    `copy.rs` and `local_finish.rs` each write it before
    `add_to_run_queue`, and `copy_child.rs` takes it from `Admitted`;
  - `tool_form_tests.rs`: `MkLocalSign` refuses a rooted caller, a tool
    namespace and a caller with no record, each before `digest_in`;
  - `capsule_spawn_proof/src/local_build/tool_sign.rs`, booted, a guest
    job: `MkToolRun` of `tool.cc-test` from spawn_proof is EPERM (unit
    4a), and `MkLocalSign` from its rooted child and from a second thread
    of that child is EPERM. The child lacks LocalSign, so this case does
    not tell the new refusal from the cap check; `tool_form_tests.rs` and
    the step `run.routes` (unit 8) do (amendment A4).
- Reverts caught: the mask keyed on the spec name; the mask on the
  installed caps alone; the mask reading `tool` from the record; a Kernel
  start keeping LocalSign; `record` without `tool_namespace`; a copy
  writing false; the refusal of `sys_local_sign` after `digest_in`;
  `MaskIn.holder` typed `Option<HolderKind>`; `copy.rs` passing a
  `ToolStart` in its `MaskIn`; `cleared` called a second time, from
  `copy.rs` with a kind of its own.
- Review: whether any other install path skips `install_caps`; whether a
  grant path other than `grant_decision` reads another word.
