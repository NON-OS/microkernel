# Proving the NØNOS kernel core: what the proofs found

This page covers the three faults the proofs found in the kernel, and the further properties.

## What the proofs found

### Any Admin holder could grant anything to anyone

The first attempt to prove capability monotonicity failed. The reason was in
`sys_cap_grant`. A capsule holding Admin could OR any bits it held into any
live process, and nothing compared those bits with the manifest of the target.
`capsule_acpi`, `capsule_policy` and `capsule_power` all requested Admin then.
`capsule_acpi` also holds Driver and Irq, and it parses firmware AML. A fault
in that parser could have handed Driver, Irq and Admin to any process on the
machine. Since the Admin split none of the three holds Admin: each holds a bit
for the calls it makes (AcpiOwner, PolicyPush, PowerControl), and no capsule
holds Admin ([Capsule.mk:6](../../userland/capsule_acpi/Capsule.mk#L6-L7 "AcpiOwner")).

![The grant bound, before and after](../media/diagram-formal-grant-bound.svg)

*Figure 7. The grant bound, before and after. Sources: [`src/syscall/microkernel/capability/grant_rule.rs:40`](../../src/syscall/microkernel/capability/grant_rule.rs#L40 "grant_decision"), [`src/process/caps_envelope.rs:30`](../../src/process/caps_envelope.rs#L30 "record").*

The model kept the old rule, so the failure is a theorem.
`AdminGrant.old_rule_grant_exceeds_admitted` ([AdminGrant.lean:72](../../formal/Formal/Proofs/AdminGrant.lean#L72 "old_rule_grant_exceeds_admitted")) builds a reachable trace in which
two signed capsules are admitted, the one holding Admin grants Admin to the
other, and the other ends up holding a capability its manifest never named.
Every step of the trace passes the real admission decision and the real gate.

The fix records an envelope for each capsule once, at spawn: the
required and optional bits of its manifest under the image ceiling, trimmed by the boot
profile, together with the installed word. The value is set once through a
compare-and-swap and cannot change afterwards
([caps_envelope.rs:33](../../src/process/caps_envelope.rs#L33 "compare_exchange")). `sys_cap_grant` now calls
`grant_rule::grant_decision` ([decide.rs:49](../../src/syscall/microkernel/capability/decide.rs#L49 "grant_decision")), which refuses a grant unless the caller holds
Admin and every bit it grants, and every bit lies inside the envelope
of the target. A process no manifest admitted has an empty envelope, so nothing can
be granted to it. No code in the tree calls the grant syscall today, so the
fix changes nothing that runs.

`AdminGrant.fixed_rule_refuses_the_old_witness` ([AdminGrant.lean:80](../../formal/Formal/Proofs/AdminGrant.lean#L80 "fixed_rule_refuses_the_old_witness")) shows that the new rule refuses
the grant the old trace made. `capability_monotonicity` then holds in full.
The regression tests in `formal_model::capability_tests` cover a grant outside
the manifest of the target, a grant inside it, a caller lacking the bit, and a
grant to or from a process that does not exist.

### One page-table writer had no W^X refusal

`AddressSpace::map_page` wrote a leaf from `ProtectionFlags` without checking
for a writable and executable request. It has no caller in the tree, so no
running code could reach the gap, but nothing would have stopped a future
caller. It now returns an error for such a request
([ops.rs:86](../../src/process/address_space/ops.rs#L86 "is_wx_violation")), and the W^X tests cover
its rule and its encoder.

### Any Admin holder could revoke from anyone

`sys_cap_revoke` asked only that the caller hold Admin, then cleared any bits
from any process. The least trusted Admin holder could take IPC from the
compositor or Network from the net stack. the project adopted a bound, and it
is built: a process may drop its own bits with a valid token alone; revoking
from another process needs Admin and being init or the parent of the target; a
process that owns the compositor, the input router, policy or a net stack
service answers to init alone. The rule is `grant_rule::revoke_decision`
([grant_rule.rs:60](../../src/syscall/microkernel/capability/grant_rule.rs#L60 "revoke_decision")).
`revoke_bound` ([Revoke.lean:34](../../formal/Formal/Proofs/Revoke.lean#L34 "revoke_bound")) and `protected_service_answers_to_init`
([Revoke.lean:51](../../formal/Formal/Proofs/Revoke.lean#L51 "protected_service_answers_to_init")) prove it over the
model, `Nonos.RevokeBound` ([RevokeBound.lean:30](../../verification/lean/Nonos/RevokeBound.lean#L30 "decision_iff")) proves it only narrows the old rule, and
`revoke_decision_is_the_model`
([CapabilityGrantRuleRefinement.lean:165](../../verification/extraction/lean/NonosExtraction/CapabilityGrantRuleRefinement.lean#L165 "revoke_decision_is_the_model")) proves the extracted Rust equals that model on
all 32 inputs, using no axiom at all.

## Further properties

These were added after the five properties. Each is stated over every
reachable state.

`dead_holds_nothing` ([Lifecycle.lean:224](../../formal/Formal/Proofs/Lifecycle.lean#L224 "dead_holds_nothing")) says that a pid with no live capsule has no mapping, owns
no private frame, holds no surface view or share right, and has no queued
message. Teardown gives back everything, and `spawn_starts_empty`
([Lifecycle.lean:231](../../formal/Formal/Proofs/Lifecycle.lean#L231 "spawn_starts_empty")) follows from
it: a capsule spawned on a reused pid inherits nothing from the earlier holder.

`handler_requires_capability` ([Handlers.lean:73](../../formal/Formal/Proofs/Handlers.lean#L73 "handler_requires_capability")) says what each modelled handler costs. Grant needs
Admin. mmap and munmap need Memory. An IPC send needs IPC. The
surface calls need GraphicsSurfaceCreate or GraphicsSurfaceMap. The bit comes
from the generated table through a syntactic test, `Req.needs`, which Lean
proves sound.

`revoke_takes_effect` ([Handlers.lean:118](../../formal/Formal/Proofs/Handlers.lean#L118 "revoke_takes_effect")) and `quarantine_takes_effect`
([Handlers.lean:134](../../formal/Formal/Proofs/Handlers.lean#L134 "quarantine_takes_effect")) say that after a revoke,
the target holds none of the revoked bits, and every syscall whose table entry
needs one of them is refused to it in the very next state. The revoke bumps
the epoch and mints a new token with a new allowlist in the same step, so no
token minted before the revoke can still be used.

`ipc_touches_only_receiver` ([Lifecycle.lean:241](../../formal/Formal/Proofs/Lifecycle.lean#L241 "ipc_touches_only_receiver")) says that an IPC send changes the inbox of the receiver
and nothing else. A message carries bytes; no capability and no frame moves
with it, which matches `IpcMessage` in `src/ipc/nonos_channel/message.rs`
([message.rs:29](../../src/ipc/nonos_channel/message.rs#L29 "IpcMessage")).

Four theorems are about the shipped table as a whole and are checked by Lean
over every entry, 190 on 2 November 2026 and 232 in the generated table now
([`formal/Formal/Data/Syscalls.lean:262`](../../formal/Formal/Data/Syscalls.lean#L262 "capTable")):

- `empty_word_reaches_only_tty_query_or_random` ([Table.lean:87](../../formal/Formal/Proofs/Table.lean#L87 "empty_word_reaches_only_tty_query_or_random")): a token with no capability
  reaches MkTtyQuery and CryptoRandom (random bytes, open to every process by a project decision) and no other syscall.
- `launcher_matters_only_for_app_launch` ([Table.lean:103](../../formal/Formal/Proofs/Table.lean#L103 "launcher_matters_only_for_app_launch")): only MkAppLaunch reads whether the
  caller is a launcher.
- `every_abi_number_is_claimed` ([Table.lean:131](../../formal/Formal/Proofs/Table.lean#L131 "every_abi_number_is_claimed")): every number the registry resolves is claimed
  by some group of the table.
- `only_attest_doc_negates` ([Gate.lean:42](../../formal/Formal/Proofs/Gate.lean#L42 "only_attest_doc_negates")): only the requirement of MkAttestDoc contains a
  negation.
