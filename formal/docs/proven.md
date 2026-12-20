# Formal model: what is proven

The properties proven over every reachable state of the model, with the further properties and the NOX settlement.

## What is proven

Every theorem below is stated for every `Platform` (every signature
primitive, image ceiling and boot profile) and every state
satisfying `Reachable P s`, the inductive closure of `Step` from boot
(`Formal/Step.lean`). File: `Formal/Headline.lean`.

1. **Capability monotonicity** (`capability_monotonicity`). Under the
   shipped grant rule, a live capsule holds nothing outside what its manifest
   declared (required and optional) under the image ceiling, nothing above
   its publisher certificate ceiling, and nothing outside the envelope
   recorded at its spawn. There is no side condition on Admin: a grant
   outside the envelope of the target is refused.
   The model also keeps the rule the kernel ran before that bound
   (`GrantRule.callerOnly`), which let an Admin holder give any bit it held
   to any process. `AdminGrant.old_rule_grant_exceeds_admitted` is a
   reachable trace under that rule in which a capsule holds a bit its
   manifest never named; `AdminGrant.fixed_rule_refuses_the_old_witness`
   shows the shipped rule refuses the same grant. `capability_bound_any_rule`
   and `capability_monotonicity_without_admin` hold under either rule.
2. **Admission soundness** (`admission_soundness`). A live capsule was
   admitted on a request whose manifest asks for nothing above the
   certificate ceiling, whose grant stays inside the manifest, whose install
   word is under the image ceiling, that carries a verifying Ed25519 and a
   verifying ML-DSA-65 publisher signature under unrevoked certificate keys,
   and that passed the structural checks and the attestation gate; its word
   is that install word trimmed by the boot profile.
3. **Syscall-gate completeness** (`syscall_gate_completeness`,
   `syscall_outside_allowlist_denied`). A handler runs for capsule `p` and
   syscall `nr` only if `p` token is its own and minted under its current
   revocation epoch and the allowlist permits of the token `nr`. The allowlist is
   derived from the word of the token at every token install, as its
   `allowlist::for_token` does, so `nr` is in the ABI and the generated cap
   table passes on the word `p` holds; the effect of the handler belongs to `nr`.
   Outside that, no handler is reached, and the only outcomes are EPERM with
   the state unchanged (Linux personality) or the caller torn down (a native
   capsule is killed). `syscall_within_manifest`: under the
   shipped grant rule, every syscall but MkAttestDoc is reached only if the
   table passes on the word the manifest declared under the image ceiling;
   `only_attest_doc_negates` proves over the generated table that MkAttestDoc
   is the one requirement with a negation.
4. **W^X preservation** (`wx_preservation`). W^X holds at boot, every step
   preserves it, so no reachable state maps a page writable and executable.
5. **Isolation preservation** (`isolation_preservation`). The invariant
   `Iso` holds at boot and every step preserves it (spawn, load, every
   handler, protect, quarantine, teardown, slot free). In a reachable state:
   two distinct capsules share a frame only as views of one surface, each of
   them the project or a receiver the project named; a private frame is mapped in
   one address space at one address; every token is bound to its capsule.
   `caps_change_only_by_target`: only an operation aimed at a capsule
   changes its capability entry. Surface sharing is the one sanctioned
   crossing and the invariant states it.

### Further properties

These hold under either grant rule unless stated, in every reachable state.

- `dead_holds_nothing`: a pid with no live capsule has no mapping, owns no
  private frame, holds no surface view or share right, and has no queued
  message. `spawn_starts_empty` follows: a new capsule inherits nothing from
  an earlier holder of its pid.
- `handler_requires_capability`: grant runs only for an Admin holder, mmap
  and munmap only for a Memory holder, an IPC send only for an
  IPC holder, the surface calls only for the matching graphics capability.
  The bit comes from the generated table.
- `revoke_takes_effect`, `quarantine_takes_effect`: after a revoke, the
  target holds none of the revoked bits, and every syscall whose table entry
  needs one of them is refused to it in the next state.
- `revoke_bound`, `protected_service_answers_to_init`: a revoke that removes
  bits from another process runs only for an Admin holder that is init or the
  target parent, and only init can revoke from a process that owns the
  compositor, the input router, policy or a net stack service. A process may
  drop its own bits with a valid token alone.
- `ipc_touches_only_receiver`: a send changes the inbox of the receiver and
  nothing else.
- `empty_word_reaches_only_tty_query_or_random`, `launcher_matters_only_for_app_launch`,
  `every_abi_number_is_claimed`, `only_attest_doc_negates`: facts about all
  193 entries of the shipped table. A token with no capability reaches only
  MkTtyQuery and CryptoRandom. Only MkAppLaunch reads the launcher question. Every ABI number
  is claimed by a table group. Only MkAttestDoc has a negated requirement.

### NOX settlement (`Formal/Nox/`)

The money of `nox/vyper` as ledger state machines, with the contracts that
settle through them: [their own page](../Formal/Nox/README.md).
