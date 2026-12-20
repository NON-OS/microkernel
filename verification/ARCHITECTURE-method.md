# Verification architecture: method

Part of [the verification architecture](ARCHITECTURE.md): the attacker the
proofs are written against, the four verification techniques, and how a Lean
theorem links to a proof over the real code.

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
