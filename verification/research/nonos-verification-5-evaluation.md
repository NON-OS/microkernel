# Evaluation and engineering

The value of a verification effort lies in the theorems it states, and also in
the defects it removes and the cost at which it does so.

**Defects found.** Writing the proofs surfaced real bugs, which is the strongest
evidence that they exercise the code rather than decorate it. The runnable path
and fuzz proofs over the real filesystem and parser code found and fixed
concrete defects in canonicalization and codec handling; the model-checking pass
over the attestation trailer deserializer motivated a bound on a length prefix
that an earlier version reserved from untrusted input, closing a
denial-of-service surface. A proof that fails to compile against the code it
includes is a bug report, and several were exactly that.

**Cost and structure.** The corpus is organized so that the expensive reasoning
is localized. The branch analysis of a validator is done once in a characterization
lemma and reused; the guarantee of an allocator is a single induction; a refinement is
a single biconditional. The core-only discipline keeps the proofs fast to check,
a full `lake build` of the specification completing in seconds, which matters
because a proof that is slow to check is a proof that is rarely checked. The
mechanical extraction adds a heavier dependency, the Charon and Aeneas toolchain
and a Lean build with a supporting library, but it is confined to its own package
so the specification corpus stays light.

**Continuous enforcement.** None of this is a one-time artifact. The hygiene
gate, the runnable and crypto proofs, the Kani harnesses, the Verus theorems, the
Lean build, the axiom profile, the extraction drift check, and the evidence
manifest all run on every push, under pinned toolchains, with the workflows
themselves hardened to cancel superseded runs and cap their time. The
verification is a property the repository maintains continuously, not a snapshot
it once achieved.

# Threat model and honest scope

The boundaries are stated plainly, because an honest scope is the point.

- **Not total functional correctness.** The security-critical properties above
  are proven; arbitrary functional behavior outside them is not. A subsystem may
  satisfy every stated property and still contain a functional defect beyond
  their scope.
- **Kani is bounded.** Model-checked properties hold up to the harness bound, not
  for unbounded inputs.
- **Known-answer vectors are conformance.** Passing standard test vectors is
  strong evidence, not a universal proof of an algorithm on every input.
- **Side channels are out of scope of these proofs.** The proofs are functional
  and structural, not timing proofs; the crypto documentation states where a
  primitive is not constant-time.
- **Hardware below the IOMMU line is trusted.** With the IOMMU backend not
  engaged, DMA safety rests on the software bounds of the broker (Theorem 7) plus
  non-malicious device hardware.
- **The extraction trusts Charon and Aeneas** and the Lean kernel; these are
  small, published, and audited, and are the trusted computing base of Layer 2c.

# Related work

The verified L4 kernel [@klein2009] proves total functional correctness of a minimal C kernel
and its refinement to the compiled code; it is the strongest whole-kernel result
and a different point on the spectrum from NØNOS, which proves a focused property
set over a larger Rust system. CompCert [@leroy2009compcert] verifies a C
compiler, addressing the compile-time gap that that kernel C-refinement also confronts;
NØNOS sidesteps part of this for its extracted functions by reasoning over the
the MIR of compiler via Charon and Aeneas [@charon; @aeneas], the same toolchain
that verifies cryptographic and systems Rust. RustBelt [@jung2018rustbelt]
establishes the soundness of the Rust type system that NØNOS relies on for its
memory-safety baseline.
