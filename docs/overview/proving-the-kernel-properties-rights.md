# Proving the NØNOS kernel core: rights, admission and the syscall gate

This page covers the first three of the five properties: capability monotonicity, admission soundness and syscall-gate completeness.

## The five properties

`formal/Formal/Headline.lean` states each property, and `formal/Axioms.lean`
prints the axioms each proof uses ([Axioms.lean:10](../../formal/Axioms.lean#L10 "axiom")). Every headline theorem uses `propext` and
`Quot.sound`, two of the three standard axioms of Lean, and nothing else. The
script `formal/scripts/check_axioms.sh` fails the build on `sorry`, on any
axiom beyond the standard three, and on an axiom declaration anywhere in `formal/`
([check_axioms.sh:10](../../formal/scripts/check_axioms.sh#L10-L12 "axiom")).

### Capability monotonicity

`capability_monotonicity` ([Headline.lean:33](../../formal/Formal/Headline.lean#L33 "capability_monotonicity")) says that in every reachable state, a capsule holds
no capability outside what its manifest declared, required or optional, under
the image ceiling. It also holds nothing above the certificate ceiling of
its publisher, and nothing outside the envelope recorded when it was spawned. The
proof runs over every step, including the grant syscall, and needs no
assumption about who holds Admin. The first version of the model could not
prove this, for a reason given under [what the proofs found](proving-the-kernel-properties-found.md#what-the-proofs-found).

The Rust it abstracts is `caps_bits.rs` in
`src/security/capsule_manifest/verify/` ([caps_bits.rs:45](../../src/security/capsule_manifest/verify/caps_bits.rs#L45 "install_caps")), `image_ceiling::gate`
([rule.rs:27](../../src/security/image_ceiling/rule.rs#L27 "gate")), the profile
trim in `profile_gate::caps` ([`src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs:59`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs#L59 "caps")), and the grant and revoke handlers
([grant_rule.rs:25](../../src/syscall/microkernel/capability/grant_rule.rs#L25 "may_grant")). The tests in
`formal_model::capability_tests` and `admission_tests`
([mod.rs:51](../../userland/kernel_proofs/src/formal_model/mod.rs#L51-L53 "admission_tests")) run those functions on
the predicates the theorem states.

### Admission soundness

`admission_soundness` ([Headline.lean:104](../../formal/Formal/Headline.lean#L104 "admission_soundness")) says that every live capsule was admitted on a request
that passed every check `preflight::run` makes
([`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:30`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L30 "run")). The manifest asks for nothing
above the certificate ceiling. The requested grant stays inside the manifest.
The install word is under the image ceiling. There is a verifying Ed25519
signature and a verifying ML-DSA-65 signature, each under a certificate key
that is not revoked and whose algorithm matches. The structural checks and the
attestation gate passed. The word on the process control block is the install
word trimmed by the boot profile.

The model keeps the request beside the capsule for its whole life, so the
theorem describes the capsule that runs, for as long as it runs. The proof that the install word is under the certificate ceiling
cites `Nonos.SpawnCaps.installed_within_ceiling` from the older corpus through
a small bridge between bit words and bit sets
([Bridge.lean:45](../../formal/Formal/Proofs/Bridge.lean#L45 "installed_within_ceiling")).

### Syscall-gate completeness

![From a trap to a handler](../media/diagram-formal-gate.svg)

*Figure 5. From a trap to a handler. Sources: [`src/syscall/entry.rs:29`](../../src/syscall/entry.rs#L29 "handle_syscall"), [`src/syscall/contract/dispatch.rs:35`](../../src/syscall/contract/dispatch.rs#L35 "dispatch").*

The trap handler of every architecture calls `syscall::entry::handle_syscall`. It
refuses a number the ABI registry does not know, then calls
`contract::dispatch` ([entry.rs:30](../../src/syscall/entry.rs#L30-L37 "from_u64")), which runs the resolver: the signature of the token, expiry
and revocation, the boot session, the ASID binding, the revocation epoch, and
the allowlist bit for the call ([resolve.rs:40](../../src/syscall/contract/resolver/resolve.rs#L40-L44 "check_token")). Only then does `handle_syscall_dispatch`
([entry.rs:25](../../src/syscall/dispatch/router/entry.rs#L25 "handle_syscall_dispatch")) reach
a handler.

`syscall_gate_completeness` ([Headline.lean:129](../../formal/Formal/Headline.lean#L129 "syscall_gate_completeness")) says that in every reachable state, a handler runs
for a capsule and a syscall number only if the capsule token is its own and
current, and the allowlist of the token permits the number. The allowlist is the one
derived from the word the capsule holds, so the generated table passes on that
word, and the effect of the handler is one that belongs to that number.
`syscall_outside_allowlist_denied` ([Headline.lean:145](../../formal/Formal/Headline.lean#L145 "syscall_outside_allowlist_denied")) gives the other side: outside the list, no
handler runs, and the only outcomes are a refusal with nothing changed or the
caller torn down.

The gate in the model follows its allowlist as it ships
([`src/syscall/contract/allowlist/derive.rs:35`](../../src/syscall/contract/allowlist/derive.rs#L35 "derive")): `derive.rs` computes two bitmaps over the
slots of the registry, one per launcher answer, from `cap_table::is_allowed` each
time a token is installed, and `decide.rs` tests one bit per call
([decide.rs:25](../../src/syscall/contract/allowlist/decide.rs#L25 "allowed")). The model
mints the list of a token the same way at spawn, grant and revoke.
`formal_model::allowlist_tests` checks that the shipped bitmaps and the
list of the model agree on every slot. Two pieces of this are now proved on the
extracted Rust: the table `derive` asks, and the bitmap it fills and `decide`
reads. [From the model to the code](proving-the-kernel-code-tie.md#from-the-model-to-the-code) gives the
detail.

`syscall_within_manifest` ([Headline.lean:173](../../formal/Formal/Headline.lean#L173 "syscall_within_manifest")) ties the gate back to admission. Under the shipped
grant rule, a syscall is reached only if the table passes on the word the
manifest declared under the image ceiling. MkAttestDoc is the one exception,
and Lean proves it is the only one: its requirement refuses a holder of
Network ([`src/syscall/contract/cap_table/mk.rs:69`](../../src/syscall/contract/cap_table/mk.rs#L69 "MkAttestDoc")), so a capsule whose boot profile removed Network may reach it although
its declared word would not.
