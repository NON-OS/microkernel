# Proving the NØNOS kernel core: the properties

The second part of [Proving the NØNOS kernel core in Lean](proving-the-kernel.md).

## The five properties

`formal/Formal/Headline.lean` states each property, and `formal/Axioms.lean`
prints the axioms each proof uses. Every headline theorem uses `propext` and
`Quot.sound`, two of the three standard axioms of Lean, and nothing else. The
script `formal/scripts/check_axioms.sh` fails the build on `sorry`, on any
other axiom, and on an axiom declaration anywhere in `formal/`.

### Capability monotonicity

`capability_monotonicity` says that in every reachable state, a capsule holds
no capability outside what its manifest declared, required or optional, under
the image ceiling. It also holds nothing above the certificate ceiling of
its publisher, and nothing outside the envelope recorded when it was spawned. The
proof runs over every step, including the grant syscall, and needs no
assumption about who holds Admin. The first version of the model could not
prove this, for a reason given below under what the proofs found.

The Rust it abstracts is `caps_bits.rs` in
`src/security/capsule_manifest/verify/`, `image_ceiling::gate`, the profile
trim in `profile_gate::caps`, and the grant and revoke handlers. The tests in
`formal_model::capability_tests` and `admission_tests` run those functions on
the predicates the theorem states.

### Admission soundness

`admission_soundness` says that every live capsule was admitted on a request
that passed every check `preflight::run` makes. The manifest asks for nothing
above the certificate ceiling. The requested grant stays inside the manifest.
The install word is under the image ceiling. There is a verifying Ed25519
signature and a verifying ML-DSA-65 signature, each under a certificate key
that is not revoked and whose algorithm matches. The structural checks and the
attestation gate passed. The word on the process control block is the install
word trimmed by the boot profile.

The model keeps the request beside the capsule for its whole life, so the
theorem describes the capsule that runs, for as long as it runs. The proof that the install word is under the certificate ceiling
cites `Nonos.SpawnCaps.installed_within_ceiling` from the older corpus through
a small bridge between bit words and bit sets.

### Syscall-gate completeness

![From a trap to a handler](../media/diagram-formal-gate.svg)

*Figure 5. From a trap to a handler. Sources: [`src/syscall/entry.rs`](../../src/syscall/entry.rs), [`src/syscall/contract/`](../../src/syscall/contract/).*

The trap handler of every architecture calls `syscall::entry::handle_syscall`. It
refuses a number the ABI registry does not know, then calls
`contract::dispatch`, which runs the resolver: the signature of the token, expiry
and revocation, the boot session, the ASID binding, the revocation epoch, and
the allowlist bit for the call. Only then does `handle_syscall_dispatch` reach
a handler.

`syscall_gate_completeness` says that in every reachable state, a handler runs
for a capsule and a syscall number only if the capsule token is its own and
current, and the allowlist of the token permits the number. The allowlist is the one
derived from the word the capsule holds, so the generated table passes on that
word, and the effect of the handler is one that belongs to that number.
`syscall_outside_allowlist_denied` gives the other side: outside the list, no
handler runs, and the only outcomes are a refusal with nothing changed or the
caller torn down.

The gate in the model follows its allowlist as it ships
(`src/syscall/contract/allowlist/`): `derive.rs` computes two bitmaps over the
slots of the registry, one per launcher answer, from `cap_table::is_allowed` each
time a token is installed, and `decide.rs` tests one bit per call. The model
mints the list of a token the same way at spawn, grant and revoke.
`formal_model::allowlist_tests` checks that the shipped bitmaps and the
list of the model agree on every slot. Two pieces of this are now proved on the
extracted Rust: the table `derive` asks, and the bitmap it fills and `decide`
reads. [From the model to the code](proving-the-kernel-code.md#from-the-model-to-the-code) gives the
detail.

`syscall_within_manifest` ties the gate back to admission. Under the shipped
grant rule, a syscall is reached only if the table passes on the word the
manifest declared under the image ceiling. MkAttestDoc is the one exception,
and Lean proves it is the only one: its requirement refuses a holder of
Network, so a capsule whose boot profile removed Network may reach it although
its declared word would not.

### W^X preservation

`wx_preservation` says that W^X holds at boot, that every step preserves it,
and so that no reachable state maps a page writable and executable. Every path
that writes a page-table leaf refuses a writable and executable permission:
`map_page`, `map_page_in_asid` and `update_page_flags` in
`src/memory/paging/manager/`, the ELF segment check, and, since this work,
`AddressSpace::map_page` in `src/process/address_space/ops.rs`. A surface view
is mapped `user_rw` or `user_ro`, which are never executable.

`formal_model::wx_tests` runs every one of the 65,536 `PagePermissions` words
through `is_wx_violation` and `to_pte_flags`, and every `ProtectionFlags`
value through its refusal and its encoder, and checks that no permission that
passes the refusal is encoded as a writable, executable leaf.

### Isolation preservation

![Memory between capsules](../media/diagram-formal-isolation.svg)

*Figure 6. Memory between capsules. Sources: [`formal/Formal/Proofs/Isolation.lean`](../../formal/Formal/Proofs/Isolation.lean), [`src/kernel_core/surface_registry/share/`](../../src/kernel_core/surface_registry/share/).*

The surface registry lets one capsule share a buffer with another. The
compositor depends on it. A model that left it out would prove an isolation the
kernel does not have, so the invariant states the share as an exception and
bounds it.

`isolation_preservation` says that the invariant holds at boot and that every
step preserves it. In a reachable state, two different capsules share a frame
only as views of one surface, and each of them is the owner of the surface or a
receiver the project named. A private frame is mapped in one address space at
one address. Every token is bound to its own capsule. `caps_change_only_by_target`
adds that only an operation aimed at a capsule changes its capabilities.

`formal_model::isolation_tests` runs random sequences of the real share rule
(`share/rule.rs`) and rights rules (`rights_rule.rs`, `rights_attach.rs`)
against a record of who the project ever named, and checks that no view is given
to anyone else and that teardown and release drop the rights they should.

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
holds Admin.

![The grant bound, before and after](../media/diagram-formal-grant-bound.svg)

*Figure 7. The grant bound, before and after. Sources: [`src/syscall/microkernel/capability/grant_rule.rs`](../../src/syscall/microkernel/capability/grant_rule.rs), [`src/process/caps_envelope.rs`](../../src/process/caps_envelope.rs).*

The model kept the old rule, so the failure is a theorem.
`AdminGrant.old_rule_grant_exceeds_admitted` builds a reachable trace in which
two signed capsules are admitted, the one holding Admin grants Admin to the
other, and the other ends up holding a capability its manifest never named.
Every step of the trace passes the real admission decision and the real gate.

The fix records an envelope for each capsule once, at spawn: the
required and optional bits of its manifest under the image ceiling, trimmed by the boot
profile, together with the installed word. The value is set once through a
compare-and-swap and cannot change afterwards. `sys_cap_grant` now calls
`grant_rule::grant_decision`, which refuses a grant unless the caller holds
Admin and every bit it grants, and every bit lies inside the envelope
of the target. A process no manifest admitted has an empty envelope, so nothing can
be granted to it. No code in the tree calls the grant syscall today, so the
fix changes nothing that runs.

`AdminGrant.fixed_rule_refuses_the_old_witness` shows that the new rule refuses
the grant the old trace made. `capability_monotonicity` then holds in full.
The regression tests in `formal_model::capability_tests` cover a grant outside
the manifest of the target, a grant inside it, a caller lacking the bit, and a
grant to or from a process that does not exist.

### One page-table writer had no W^X refusal

`AddressSpace::map_page` wrote a leaf from `ProtectionFlags` without checking
for a writable and executable request. It has no caller in the tree, so no
running code could reach the gap, but nothing would have stopped a future
caller. It now returns an error for such a request, and the W^X tests cover
its rule and its encoder.

### Any Admin holder could revoke from anyone

`sys_cap_revoke` asked only that the caller hold Admin, then cleared any bits
from any process. The least trusted Admin holder could take IPC from the
compositor or Network from the net stack. the project adopted a bound, and it
is built: a process may drop its own bits with a valid token alone; revoking
from another process needs Admin and being init or the parent of the target; a
process that owns the compositor, the input router, policy or a net stack
service answers to init alone. The rule is `grant_rule::revoke_decision`.
`revoke_bound` and `protected_service_answers_to_init` prove it over the
model, `Nonos.RevokeBound` proves it only narrows the old rule, and
`revoke_decision_is_the_model` proves the extracted Rust equals that model on
all 32 inputs, using no axiom at all.

## Further properties

These were added after the five properties above. Each is stated over every
reachable state.

`dead_holds_nothing` says that a pid with no live capsule has no mapping, owns
no private frame, holds no surface view or share right, and has no queued
message. Teardown gives back everything, and `spawn_starts_empty` follows from
it: a capsule spawned on a reused pid inherits nothing from the earlier holder.

`handler_requires_capability` says what each modelled handler costs. Grant needs
Admin. mmap and munmap need Memory. An IPC send needs IPC. The
surface calls need GraphicsSurfaceCreate or GraphicsSurfaceMap. The bit comes
from the generated table through a syntactic test, `Req.needs`, which Lean
proves sound.

`revoke_takes_effect` and `quarantine_takes_effect` say that after a revoke,
the target holds none of the revoked bits, and every syscall whose table entry
needs one of them is refused to it in the very next state. The revoke bumps
the epoch and mints a new token with a new allowlist in the same step, so no
token minted before the revoke can still be used.

`ipc_touches_only_receiver` says that an IPC send changes the inbox of the receiver
and nothing else. A message carries bytes; no capability and no frame moves
with it, which matches `IpcMessage` in `src/ipc/nonos_channel/message.rs`.

Four theorems are about the shipped table as a whole and are checked by Lean
over all 190 entries:

- `empty_word_reaches_only_tty_query_or_random`: a token with no capability
  reaches MkTtyQuery and CryptoRandom (random bytes, open to every process by a project decision) and no other syscall.
- `launcher_matters_only_for_app_launch`: only MkAppLaunch reads whether the
  caller is a launcher.
- `every_abi_number_is_claimed`: every number the registry resolves is claimed
  by some group of the table.
- `only_attest_doc_negates`: only the requirement of MkAttestDoc contains a
  negation.

