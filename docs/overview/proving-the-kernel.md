# Proving the NØNOS kernel core in Lean

eKisNonos, 2 November 2026

What NØNOS proves about its kernel in Lean 4 is set out here, with how the
proofs are tied to the Rust that ships, what the work found in the kernel, and
what it does not cover. It is written for someone who wants to check the claims,
so every statement names the file, the theorem or the test it comes from.

## What NØNOS is

NØNOS is an operating system for x86_64 computers. Its kernel is a capability
microkernel written in Rust. The kernel runs in ring 0. Device drivers, the
network stack, the desktop and the apps run in ring 3, each as a signed
capsule. A capsule starts with the capabilities its signed manifest asks for,
cut down by the publisher certificate and by a ceiling baked into the image,
and with nothing else. On machines with Intel VT-d or AMD-Vi enabled, the IOMMU
confines each device DMA to the buffers granted to the driver that claimed
it. A boot keeps nothing on a disk unless the person installs, and the browser
and terminal reach the network through the Nym mixnet unless the person picks
another route. [The overview](README.md) and [the architecture
page](architecture.md) give the full picture.

![The kernel in ring 0 and everything else in ring 3](../media/diagram-layers.svg)

*Figure 1. The kernel in ring 0 and everything else in ring 3. Source: [`docs/overview/architecture.md`](architecture.md).*

A kernel like this makes a small number of promises that everything else
depends on. A capsule holds only the authority it was admitted with. A system
call reaches its handler only if the caller holds the capability the call
needs. No page is writable and executable at once. One capsule cannot read or
write the memory of another capsule, except through a surface the project chose to
share. These are the properties this page is about.

## The checks that existed before

The repository already checked a great deal about its own code before the work
described here. There are four kinds of check, and Figure 2 shows how they
relate.

![What is proven, and about what](../media/diagram-formal-layers.svg)

*Figure 2. What is proven, and about what. Sources: [`formal/README.md`](../../formal/README.md), [`verification/lean/README.md`](../../verification/lean/README.md).*

When this work started, `verification/lean` held 191 Lean modules with 1,503
theorems in 21,474 lines. Each module models one mechanism. `Nonos.SpawnCaps` proves that the
word `install_caps` puts on a new process is under the publisher ceiling.
`Nonos.Dispatch` proves that an unregistered syscall is refused. `Nonos.Paging`
proves facts about page permission flags. The `Stark` directory proves the
field arithmetic, Merkle binding, FRI folding and constraint soundness that the
attestation verifier rests on. Each theorem in that tree has a counterpart
that checks the code, listed in its README.

Below the Lean layer, Verus and Kani check the bit operations themselves
(`verification/verus/src/capabilities.rs`, `page_permissions.rs`,
`page_global.rs`, `ipc_lengths.rs`). `verification/extraction` lowers kernel
functions through the rustc MIR with Charon and translates them to Lean with
Aeneas; at the start it covered 978 functions in 285 crates. The `userland/*_proofs` crates include the
source files of the kernel itself with `#[path]` and run them on the host with
`cargo test`; `kernel_proofs` alone has more than two thousand tests.

What the tree did not have was a model of the kernel as a whole. Each Lean
module looked at one function. None of them said what happens when spawn,
grant, revoke, map, unmap, IPC, surface sharing and teardown interleave in any
order, which is where the promises above can fail. `formal/` is that model.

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
Every theorem on this page is stated over `Reachable`, for every value of `P`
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

## The rest of this account

- [The properties and what they found](proving-the-kernel-properties.md): the five properties, the three faults the proofs found in the kernel, and the further properties.
- [From the model to the code](proving-the-kernel-code.md): how the corpus grows, how the model is held to the Rust it describes, what the model leaves out, how to reproduce every result, and the work in numbers.
