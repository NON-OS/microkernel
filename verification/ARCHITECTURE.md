# NØNOS verification architecture

This document describes how NØNOS is verified and what the verification does and
does not establish. It is written for engineers and cryptographers who want to
audit the claims rather than take them on faith. Every property below is checked
by machine on the code in this repository, and every check is reproducible from
a clean checkout.

## The thesis

A proof is only as useful as the distance between the thing proved and the thing
that runs. A kernel that carries a formal model in Lean or Coq has proved
something about the model. Whether the C or Rust that boots on the machine
refines that model is a separate question, and usually an unanswered one. That
gap is where real defects live.

NØNOS is verified on the other side of that gap. The proofs run the actual
`src/` and capsule source, included unmodified through Rust `#[path]`
mechanism, and check it against the properties that matter. Where a property
is naturally stated as an abstract theorem, it is stated in Lean and then shown,
with a second proof over the real code, that the implementation satisfies it. The
model is never left standing on its own.

## Threat model

The proofs are written against an attacker with the capabilities below, which is
the standard threat model for a microkernel that runs untrusted capsules and
talks to untrusted peripherals and networks.

- The bytes of any capsule image, its signature, and its ELF headers.
- The bytes of any network packet the system receives.
- The bytes any peripheral returns, including a USB device descriptors and a
  the identify structure of storage device.
- The arguments any userspace process passes across the syscall boundary.
- The contents of a persisted anti-rollback record, subject to the monotonic
  counter the TPM enforces.

The attacker does not control the code under `src/` or the capsules, the signing
keys, or the verification tools. Physical attacks below the TPM boundary, fault
injection, and analog side channels are out of scope, as is any timing channel
the constant-time work does not cover.

## The four instruments

Four verification techniques are used, each where it is the right tool.

Runnable known-answer tests and fuzzing check the real primitives against the
published standards and against large adversarial input sets. This is the right
instrument for cryptographic primitives, where correctness means agreement with
a specification vector, and for parsers, where safety means no panic and no
out-of-bounds access on any input. The crates under `userland/*_proofs` and
`nonos-bootloader/boot_proofs` include the real source and run it on the host.

Kani model-checks the same code over all inputs within a bound rather than a
sample. It discharges totality claims: a decode never panics, an arithmetic
step never overflows, a returned slice never escapes its buffer, for every input
of the checked shape. Kani harnesses sit beside the runnable tests under
`#[cfg(kani)]`.

Verus proves deductive properties directly on Rust, with an SMT backend. It is
used for the bit-level security algebra of the kernel: capabilities, IPC length
gates, and page-table permission encodings. See `verification/verus`.

Lean 4 states the abstract security theorems and proves them about a
mathematical model. Each Lean theorem names the code proof that discharges the
same property on the implementation, so the model connects to what runs. See
`verification/lean`.

## How the layers connect

For every property that has both a specification and an implementation proof,
the two are linked by name. The Lean theorem `AntiRollback.no_rollback_after_boot`
states that once a version boots, no strictly older version is ever accepted
again. The tests in `boot_proofs` hold the TPM floor of the real loader to it: the
floor is raised only after a kernel is verified and never lowered, a counter the project deletes reads above its old floor when defined again, and the floor rule
refuses an index below it in every profile. The Lean theorem `Capability.attenuate_confines` states that an
attenuated token grants nothing the parent lacked; the Verus proof in
`capabilities.rs` proves the kernel `bits & mask` operation implements it. The
mapping is recorded in `verification/lean/README.md`.

The result is a refinement chain: an abstract security theorem in Lean, refined
onto the real Rust by Verus or Kani, resting on primitives checked against the
standard vectors. A reader who trusts the chain need only audit the links.

## Coverage by subsystem

What is proved for each subsystem, and how, is on [its own page](ARCHITECTURE-coverage.md).

## Reproducing the proofs

Each layer is checked independently.

```sh
# Runnable proofs and fuzzing (host)
for c in crypto_proofs net_proofs kernel_proofs driver_proofs usb_proofs \
         fs_proofs stark_proofs nvme_proofs usb_msc_proofs \
         virtio_net_proofs xhci_proofs virtio_blk_proofs e1000_proofs \
         rtl8139_proofs; do
  ( cd userland/$c && cargo test --release )
done
( cd nonos-bootloader/boot_proofs && cargo test --release )

# Kani, all-input model checking
( cd userland/kernel_proofs && cargo kani )

# Verus, deductive proofs on Rust
( cd verification/verus && verus --crate-type=lib src/lib.rs )

# Lean, specification theorems
( cd verification/lean && lake build )
```

The Lean job runs in CI on every push and reports success only when `lake
build` reports zero errors. The runnable, Kani, and Verus gates were dropped
from CI in a workflow consolidation; they are reproducible with the commands
above, and restoring them as push gates is tracked in an open pull request. A proof that
does not run in CI can rot silently, and two of the driver crates did exactly
that before this document was corrected, so the distinction is stated here
rather than papered over.

## What you must trust

A proof reduces trust; it does not eliminate it. To rely on these results you
trust the following, and nothing about a hand-written model of the code.

- The four checkers, each to be sound for the property it reports: `cargo test`
  to run the tests as written, Kani and its CBMC backend to model-check within
  the stated bound, Verus and its SMT backend to be a sound proof checker, and
  Lean 4 to be a sound proof kernel. Each is pinned to a specific version in the
  continuous integration workflow.
- That the `#[path]` inclusion pulls the source that ships. The proof crates
  include files from `src/` and the capsules by relative path, not a copy, so a
  divergence between the proved code and the built code is a build error rather
  than a silent difference.
- The small set of shims, named in each crate: the syscall clock, the RNG used
  only by signing and key generation and never by verification, the TPM and
  NVRAM write in the boot proofs, and the entropy source. No verification path
  depends on a shimmed value.
- The standard vectors, taken from the cited RFC and NIST documents.

## What is not claimed

The verification is broad but bounded, and it is worth being exact about the
edges.

The cryptographic primitives are proved functionally correct against their
standards, and their comparison logic constant time by construction. No timing
side-channel analysis such as dudect is run, and no static constant-time
verifier such as ct-verif. A residual timing leak in code not marked constant
time would not be caught here.

Memory safety and the stated security invariants are proved on the surfaces
listed above. Full functional correctness of the whole kernel is not proved. That
is a different and far larger undertaking, a fully verified kernel, and it is not what
this stack sets out to do.

The post-quantum signature path (ML-DSA-65) is a C library reached through an
FFI shim. It cannot be host-included as Rust and so is not covered by these
crates. It requires a bootloader-side FFI harness, which is future work.

The Kani and Verus and Lean proofs are checked by their respective tools, pinned
to specific versions in CI. The runnable proofs are checked by `cargo test`.
None of these tools proves the absence of a defect outside the property it
checks.

Two Lean modules state their own limits explicitly. The STARK field module
proves the ring laws of modular arithmetic for every modulus; the existence
of multiplicative inverses depends on the Goldilocks modulus being prime and
is checked on the real field code by its known-answer tests, not stated
abstractly. The Merkle binding theorem is conditional on injectivity of the
compression function: collision resistance of BLAKE3 remains an assumption
here exactly as it is everywhere else in this document.

## Findings

Writing the proofs surfaced two defects in the kernel ZK verifier, both fixed in
the same change that added the proof that catches them. The PLONK verifier
`ct_is_all_zero` returned one for an all-zero input but `0xFE` otherwise, so the
verifier `1 - ct_is_all_zero(commitment)` underflowed for any nonzero
commitment: a panic in debug, and in release a wrapped value that corrupts the
validity flag. The range verifier accepted a degenerate zero-bit proof, in which
the structure checks pass vacuously and no bit proofs are examined, so attacker
bytes verified as valid. Both are fixed and both are now covered by the fuzz that
found them.

One hygiene issue was reported rather than changed: the NVMe identify parsers
read fixed offsets with no length check on their byte-slice argument. This is
safe today because the only caller passes a fixed 4096-byte DMA slice, but the
public function does not enforce that precondition and would panic on a short
slice. It is left to the driver owner because it is not currently reachable.
