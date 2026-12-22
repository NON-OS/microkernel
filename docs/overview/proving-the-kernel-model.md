# Proving the NØNOS kernel core: the model

This page covers the Lean model of the kernel and the tables read from the code.

## The model

`formal/` is a Lake project pinned to Lean 4.15.0
([lean-toolchain:1](../../formal/lean-toolchain#L1 "v4.15.0")) with no dependency beyond
core Lean and the existing `verification/lean` package, which it cites as a
path dependency ([lakefile.toml:9](../../formal/lakefile.toml#L9 "verification/lean")). It builds from a clean checkout in about six seconds on the
machine used for this work.

![The kernel as one state machine](../media/diagram-formal-state-machine.svg)

*Figure 3. The kernel as one state machine. Sources: [`formal/Formal/State.lean:142`](../../formal/Formal/State.lean#L142 "State"), [`formal/Formal/Step.lean:238`](../../formal/Formal/Step.lean#L238 "Step").*

The state has five parts, each named after the kernel structure it stands for
([State.lean:142](../../formal/Formal/State.lean#L142 "State")).

- Capsules. For each pid with a live capsule: the request it was admitted on,
  the word it was admitted with, the word it holds now, its grant envelope,
  its revocation epoch and its token. The token carries the subject pid, the
  epoch it was minted under, its permission word, and the syscall allowlist
  derived from that word.
- Mappings. For each pid and each virtual page, the frame mapped there and its
  permissions.
- Frames. Each physical frame is free, private to one process, or held by one
  surface slot.
- Surfaces. Each slot of the surface registry: its owner, the receivers the project named with their write bits, every receiver the project has ever named,
  the processes holding a view, and whether the project has released it.
- Inboxes. For each pid, the messages queued for it. A message is bytes.

The step relation lists every way the state changes
([Step.lean:238](../../formal/Formal/Step.lean#L238 "Step")). Spawn adds a capsule if
the admission decision passes. Load maps a fresh frame for the ELF loader or a
stack. Call runs a handler for a capsule that passed the syscall gate. Deny is
a refused call, which leaves the state alone for a Linux-personality process
and tears down a native capsule. Protect changes the permissions of a page.
Quarantine is a revoke the kernel makes on its own. Teardown removes a process and
everything it held. Surface free reclaims a slot whose last view is gone.

The handlers with an effect in the model are capability grant and revoke, mmap
and munmap, IPC send, and the four surface calls: register, share, attach and
release ([Step.lean:182](../../formal/Formal/Step.lean#L182 "Effect")). Every other handler is modelled as having no effect on this state.

`Reachable P g s` holds for every state `s` the steps can reach from boot
([Step.lean:274](../../formal/Formal/Step.lean#L274 "Reachable")).
Every theorem in this account is stated over `Reachable`, for every value of `P`
and, where it is not fixed, every grant rule `g`.

`P` is a `Platform` ([Admission.lean:31](../../formal/Formal/Admission.lean#L31 "Platform")). It holds what the model does not compute: the signature
primitive (`alg_id::verify`), the publisher-key revocation list, the image
ceiling, the bits the boot profile leaves, and whether a caller is a launcher.
Because these are parameters, the model declares no axiom. A theorem that
holds for every `sigVerify` holds for the real one. What Lean cannot say is
that the real one is unforgeable; the README lists that as an assumption.

## Tables read from the code

A model of the syscall gate is only as good as its copy of the syscall table.
Writing the table by hand would let it drift from the code without anyone
noticing. [`formal/scripts/gen_tables.py:485`](../../formal/scripts/gen_tables.py#L485 "main") reads it from the Rust instead.

![How the model keeps up with the code](../media/diagram-formal-drift.svg)

*Figure 4. How the model keeps up with the code. Sources: [`formal/scripts/gen_tables.py:485`](../../formal/scripts/gen_tables.py#L485 "main"), [`userland/kernel_proofs/src/formal_model/`](../../userland/kernel_proofs/src/formal_model/).*

The script reads four things:

- the capability bits from `capability_table!` in
  `src/capabilities/types/defs.rs`
  ([gen_tables.py:64](../../formal/scripts/gen_tables.py#L64 "capability_bits")): 41 on
  2 November 2026, 52 in the generated table now
  ([CapBits.lean:17](../../formal/Formal/Data/CapBits.lean#L17 "capabilityBits"));
- the syscall numbers from `src/syscall/numbers/defs.rs`, kept to those
  the ABI registry resolves
  ([gen_tables.py:86](../../formal/scripts/gen_tables.py#L86 "syscall_numbers")): 190 on
  2 November 2026, 232 in the generated table now;
- every arm of the ten groups `cap_table::is_allowed` consults, in the order it
  consults them ([mod.rs:43](../../src/syscall/contract/cap_table/mod.rs#L43-L52 "crypto"),
  [gen_tables.py:260](../../formal/scripts/gen_tables.py#L260 "table_order")), with each `can_*` helper expanded into the capability test it
  makes;
- the algorithms `NONOS_PRODUCTION_POLICY` requires a signature for, which
  are Ed25519 and ML-DSA-65
  ([gen_tables.py:353](../../formal/scripts/gen_tables.py#L353 "signature_policy"),
  [policy.rs:28](../../src/security/nonos_id_cert/policy.rs#L28 "NONOS_PRODUCTION_POLICY")).

It writes them as Lean data under `formal/Formal/Data`. The
requirement of a syscall becomes a small expression over `has i`, `valid`, `launcher`,
`not`, `and` and `or`. MkCapsuleLoad, for example, becomes
`valid and has CoreExec and has IPC and has Memory`
([`formal/Formal/Data/Syscalls.lean:294`](../../formal/Formal/Data/Syscalls.lean#L294 "MkCapsuleLoad")). The parser refuses any
construct it does not recognise, so a new kind of check in the Rust stops the
script and does not get silently dropped.

Two checks hold the data to the code. CI reruns the script and fails if the
output differs from the committed files
([lean.yml:147](../../.github/workflows/lean.yml#L147 "gen_tables")). The `kernel_proofs` crate reads the
Lean files back at test time
([lean_table.rs:28](../../userland/kernel_proofs/src/formal_model/lean_table.rs#L28 "SYSCALLS")) and asks the real `cap_table::is_allowed`, and
the real allowlist the kernel derives from a token, the same question on every syscall in the
table, for both launcher answers and several hundred capability words.
During this work a work area added two syscalls, MkSurfaceFenceRelease and
MkSurfaceFenceWait
([`formal/Formal/Data/Syscalls.lean:171`](../../formal/Formal/Data/Syscalls.lean#L171 "MkSurfaceFenceRelease")). Both checks failed until the tables were regenerated,
which is what they are for.
