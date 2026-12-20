# Proving the NØNOS kernel core: the model

This page covers the Lean model of the kernel and the tables read from the code.

## The model

`formal/` is a Lake project pinned to Lean 4.15.0 with no dependency beyond
core Lean and the existing `verification/lean` package, which it cites as a
path dependency. It builds from a clean checkout in about six seconds on the
machine used for this work.

![The kernel as one state machine](../media/diagram-formal-state-machine.svg)

*Figure 3. The kernel as one state machine. Sources: [`formal/Formal/State.lean`](../../formal/Formal/State.lean), [`formal/Formal/Step.lean`](../../formal/Formal/Step.lean).*

The state has five parts, each named after the kernel structure it stands for.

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

The step relation lists every way the state changes. Spawn adds a capsule if
the admission decision passes. Load maps a fresh frame for the ELF loader or a
stack. Call runs a handler for a capsule that passed the syscall gate. Deny is
a refused call, which leaves the state alone for a Linux-personality process
and tears down a native capsule. Protect changes the permissions of a page.
Quarantine is a revoke the kernel makes on its own. Teardown removes a process and
everything it held. Surface free reclaims a slot whose last view is gone.

The handlers with an effect in the model are capability grant and revoke, mmap
and munmap, IPC send, and the four surface calls: register, share, attach and
release. Every other handler is modelled as having no effect on this state.

`Reachable P g s` holds for every state `s` the steps can reach from boot.
Every theorem in this account is stated over `Reachable`, for every value of `P`
and, where it is not fixed, every grant rule `g`.

`P` is a `Platform`. It holds what the model does not compute: the signature
primitive (`alg_id::verify`), the publisher-key revocation list, the image
ceiling, the bits the boot profile leaves, and whether a caller is a launcher.
Because these are parameters, the model declares no axiom. A theorem that
holds for every `sigVerify` holds for the real one. What Lean cannot say is
that the real one is unforgeable; the README lists that as an assumption.

## Tables read from the code

A model of the syscall gate is only as good as its copy of the syscall table.
Writing the table by hand would let it drift from the code without anyone
noticing. `formal/scripts/gen_tables.py` reads it from the Rust instead.

![How the model keeps up with the code](../media/diagram-formal-drift.svg)

*Figure 4. How the model keeps up with the code. Sources: [`formal/scripts/gen_tables.py`](../../formal/scripts/gen_tables.py), [`userland/kernel_proofs/src/formal_model/`](../../userland/kernel_proofs/src/formal_model/).*

The script reads four things:

- the 41 capability bits from `capability_table!` in
  `src/capabilities/types/defs.rs`;
- the 190 syscall numbers from `src/syscall/numbers/defs.rs`, kept to those
  the ABI registry resolves;
- every arm of the ten groups `cap_table::is_allowed` consults, in the order it
  consults them, with each `can_*` helper expanded into the capability test it
  makes;
- the algorithms `NONOS_PRODUCTION_POLICY` requires a signature for, which
  are Ed25519 and ML-DSA-65.

It writes them as Lean data under `formal/Formal/Data`. The
requirement of a syscall becomes a small expression over `has i`, `valid`, `launcher`,
`not`, `and` and `or`. MkCapsuleLoad, for example, becomes
`valid and has CoreExec and has IPC and has Memory`. The parser refuses any
construct it does not recognise, so a new kind of check in the Rust stops the
script and does not get silently dropped.

Two checks hold the data to the code. CI reruns the script and fails if the
output differs from the committed files. The `kernel_proofs` crate reads the
Lean files back at test time and asks the real `cap_table::is_allowed`, and
the real allowlist the kernel derives from a token, the same question on all
190 syscalls, for both launcher answers and several hundred capability words.
During this work a work area added two syscalls, MkSurfaceFenceRelease and
MkSurfaceFenceWait. Both checks failed until the tables were regenerated,
which is what they are for.
