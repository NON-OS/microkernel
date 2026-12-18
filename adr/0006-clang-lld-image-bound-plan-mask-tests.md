# ADR 0006, plan: the files, tests and reverts of the mask

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Unit
4b, trust path, with the [mask](0006-clang-lld-image-bound-plan-mask.md)
page: what the unit built, each test and each revert it catches. Built is
not booted: every answer below is a host test or a prediction.

## Files

- New: `src/security/local_build/sign_mask.rs`, pure: the prefix rule,
  `cleared` and `words`, the one arithmetic of the three words.
- Kernel: `install_caps.rs`, `params.rs`, `install.rs`, `copy.rs`,
  `local_finish.rs`, `preflight.rs`, `preflighted.rs`,
  `admitted_copies/mod.rs`, `copy_child.rs`, `pcb_hold.rs`,
  `tool_mark.rs`, the `mod.rs` of `process`, `process/core` and
  `security/local_build`, `local_sign.rs`, `mk_trust.rs`; none passed
  125 lines, and `install.rs`, at 142, did not grow.
- spawn_proof: `tool_sign.rs` (new) in
  `userland/capsule_spawn_proof/src/local_build/`, its root
  `local_build.rs`, two child modes in `main.rs`.
- Proofs, in `userland/kernel_proofs/src/`: `sign_mask.rs` and, for
  Kani, `grant_rule.rs` mounted in the `mod.rs` of
  `security/local_build`; the workbench rule named in the `mod.rs` of
  `security` where `sign_mask.rs` reads it; `holder_sites.rs` (one file,
  three sites); `spawn_tests.rs`, `gates.rs` of `lab_net` and
  `manifest_tests.rs` of `secret_log` read the new calls.

## Tests

In `kernel_proofs/src/process/local_build/`, each failing on main:

- `mask_tests.rs`: for every holder kind, starter, namespace and tree,
  over caps, envelopes and member grants, `cleared` is the rule of the
  mask page; of the words `words` gives, none holds a cleared bit, the
  installed word is in the bound and every bit taken is said;
  `grant_decision` over the bound refuses each; the install role with
  every bit and no holder loses LocalSign, and `install_caps` reads no
  name; each `[CAP-DENY]` name is that of its bit in the `Capability`
  table, and every bit `cleared` takes has one. Its Kani twin is
  `mask_harness.rs` in `security/local_build`, over the same `words`,
  for every caps, envelope, member grants and boot profile word.
- `mask_glue_tests.rs`: `install_caps` from its inputs to its one call
  of `words` line for line, one `let` of each input and none of a word;
  no input read after the call, each write one of `w`; the kind read off
  the token and the starter off the `ToolStart` it is given, and no
  record; three calls of `install_caps`, `copy.rs` and `local_finish.rs`
  passing no token and no tool and naming no kind, `copy.rs` with
  `tool_namespace` and `tree` from its params; `cleared` called in
  `install_caps` alone.
- `mask_line_tests.rs`: on each of the three paths the `[CAP-DENY]`
  lines are written after the last fallible step, just before the queue,
  and nowhere else.
- `tool_namespace_tests.rs`: the prefix rule; `preflight` sets it,
  `record` writes it and gives it to `Admitted`, `copy.rs` and
  `local_finish.rs` write it before the queue, `copy_child.rs` takes it
  from `Admitted`; one writer, `set_tool_namespace`, named in
  `pcb_hold.rs` and `tool_mark.rs` alone, which stores what it is given,
  called by `mark_tool_namespace` with `on`; a thread copies it.
- `tool_form_tests.rs`: `MkLocalSign` refuses no pid, a rooted caller
  and a tool namespace, asked of the process, before `digest_in`; a pid
  with no live record reads as rooted and as of a tool namespace; the
  comment of `mk_trust.rs` names every holder; `tool_sign.rs` takes the
  end by SIGSYS alone, at the status the kernel gives it.
- `holder_pin_tests.rs`, `holder_tests.rs`, `holder_record_tests.rs`,
  `start_glue_tests.rs` of unit 4a hold with the new site and field.

`capsule_spawn_proof/src/local_build/tool_sign.rs`, booted, a guest job:
`MkToolRun` of `tool.cc-test` from spawn_proof is EPERM (unit 4a); its
rooted child, started in the modes `sign` and `sign-thread`, asks
`MkLocalSign` on its main thread and on a second thread, lacks
LocalSign, and is ended by the cap check
([mask](0006-clang-lld-image-bound-plan-mask.md) page); EPERM or that
end by SIGSYS passes, a trailer or any other exit fails.
`tool_form_tests.rs` and the step `run.routes` (unit 8) tell the new
refusal from the cap check (amendment A4).

## Reverts caught

Each was planted in the tree and the tests of `process::local_build` run
on it; each failed one to three tests, and the tree was restored:

- the plan list: the mask keyed on the spec name; the mask on the
  installed caps alone; the mask reading `tool` from the record; a
  Kernel start keeping LocalSign; `record` without `tool_namespace`; a
  copy writing false; the refusal of `sys_local_sign` after `digest_in`;
  `MaskIn.holder` typed `Option<HolderKind>`; `copy.rs` passing a
  `ToolStart` in its `MaskIn`; `cleared` called a second time, from
  `copy.rs` with a kind of its own; the mask after `spawn_word`; a
  holder keeping LocalSign in a tool namespace; a local build masked as
  of a tree; a wider prefix, `systems.nonos.tool` with no dot; `inherit`
  without `tool_namespace`; a local build writing true; a pid with no
  live record read as of no tool namespace;
- the refusal asked of the thread, `current_pid`; the refusal without
  each of its two clauses (a source test); the refusal admitting a
  caller with no pid; a copy masked without its tree, or as of no tool
  namespace; `mark_tool_namespace` writing false; `set_tool_namespace`
  storing false (a behaviour test); a second writer of the field; the
  `[CAP-DENY]` names swapped, or one bit with no name; the lines written
  before `member_grants`; `tool_sign.rs` taking any failed exit, or the
  status of another signal, as the refusal; a file outside `ALLOWED`
  naming `LocalSignHolder`; the comment of `mk_trust.rs` left as it was;
- after review, each kernel build compiling: `let envelope = envelope |
  clear;` before the call of `words`; `let by =
  by.and(Some(StartedBy::Caller));` after `let by`; `declare` given the
  envelope; a second `let w` giving the declared word the cleared bits;
  `words` cutting the envelope unmasked, or saying the caps alone as
  taken; the lines in `install_caps` again, or in `copy.rs` before its
  stacks; `set_tool_namespace(false)` after the mark in
  `tool_finish.rs`, or after the inherit in `thread_spawn.rs`.

## Review

- Whether another install path skips `install_caps`: the three words are
  written there alone; `spawn_guest.rs` installs 0 for a Linux guest.
- Whether a grant path other than `grant_decision` reads another word:
  `sys_cap_grant` reads the bound through `grant_decision`
  ([`decide.rs:49`](../src/syscall/microkernel/capability/decide.rs#L49 "grant_decision")).
- The attestation record keeps the caps before the mask, as the gate
  admitted them, trimmed by the profile alone
  ([`preflighted.rs:66`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflighted.rs#L66 "record_attested");
  a copy,
  [`copy.rs:107`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/copy.rs#L107 "params.caps"));
  [`identity.rs:26`](../src/process/foreign/seal/identity.rs#L26 "e.caps")
  passes them on, so a receipt may name a bit the mask or the workbench
  rule took; carried to the unit that owns attestation.
