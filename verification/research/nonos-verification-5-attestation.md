# The transparent STARK attestation gate

Admission to execution is governed by a proof, not by provenance. Each capsule
carries a transparent, post-quantum STARK establishing membership of its
measurement in an enrolled policy commitment; the kernel re-verifies it at every
spawn, before the process receives memory, and the bootloader verifies the
kernel measurement the same way before the jump.

## Structure of the proof system

The gate is a scalable transparent argument of knowledge, chosen because it needs
no trusted setup and rests only on the collision resistance of a hash. A
computation is expressed as an algebraic intermediate representation: an
execution trace laid out as a table over a finite field, together with a set of
polynomial constraints that hold on every row of a correct trace and fail
somewhere on an incorrect one. Membership of a measurement in the enrolled policy
is encoded as a fixed-depth Merkle authentication path, and the constraint system
asserts, row by row, that each step of the path hashes correctly to the next,
ending at the committed root. The prover commits to the trace and to the
low-degree extension of its constraint polynomials through Merkle trees over the
field, and proves proximity to a low-degree codeword with the FRI protocol, whose
folding rounds reduce a claim about a large codeword to a claim about a small one.
The verifier is made non-interactive by deriving its challenges from the
transcript with a Fiat-Shamir hash, so the same code produces and checks the
proof and the challenges cannot be ground against.

The measurement itself is a length-prefixed encoding of the capsule image hash,
the granted capability mask, the policy epoch and a domain separator, hashed into
the field. Length prefixing makes the encoding injective, which is what stops a
capsule from presenting a measurement that collides with another under a
different field split; this injectivity is one of the Lean theorems. The trailer
that carries the proof through the image is parsed by untrusted code, so its
deserializer is proven total: it terminates without panic and reserves no buffer
larger than the bytes it actually holds, on every input, which closes the
denial-of-service and out-of-bounds surface a hostile trailer would otherwise
open.

## What is proven, and what is assumed

The attestation body adds 203 further Lean theorems (the `Nonos/Stark/` modules
with `SigningKey` and `KeyLifecycle`): soundness and collision-freedom of the
Merkle membership relation; injectivity of the length-prefixed measurement
encoding; binding of a proof to its capsule identity, capability mask, policy
epoch and domain; totality and bounds-safety of the untrusted trailer parser;
and the rollback, revocation and validity-window discipline of the signing keys.
These pin the model that the spawn gate refines; the runnable `stark_proofs`
crate and the Kani totality harness discharge the parser obligations on the real
code.

**Proposition 15 (Admission soundness, informal).** Under the soundness of the
FRI-based STARK and the collision-resistance of the measurement hash, a capsule
whose measurement is not enrolled under the policy commitment cannot produce a
trailer the gate accepts, except with negligible probability. The gate accepts
only the conjunction of the root, context and enrollment checks
(`stark_attestation.rs`, Verus-checked).

# The axiom policy and the proof-corpus commitment

Admissibility (Definition 1) is enforced by `AxiomProfile.lean`, which the CI
Lean job runs as a gate. Beyond enforcement, the proven corpus is bound to a
single reproducible value.

**Definition 16 (Proof-corpus root).** Let $\Sigma$ be the sequence, in a fixed
canonical order, of the SHA-256 digests of every Lean source in the corpus, the
pinned toolchain identifier, and the textual axiom-profile output. The
proof-corpus root is $\rho = \mathrm{SHA\text{-}256}(\Sigma)$.

The generator refuses to emit $\rho$ unless the corpus builds and every profiled
theorem is admissible; a single `sorry` or a non-standard axiom aborts it. Thus
$\rho$ is a 32-byte commitment whose existence certifies that a specific corpus,
under a specific toolchain, is fully proven under $\mathcal{S}$. The design for
binding $\rho$ as a public input of the boot attestation of the kernel, so that the
boot proof commits to the exact set of proven properties, is specified
separately; it is an engineering binding, not a proof of the Lean kernel itself,
and is stated as such.

# Reproducibility and the evidence manifest

Every claim is reproducible from a clean checkout: source hygiene, the runnable
and Kani proofs, `lake build` and `lake env lean AxiomProfile.lean` for the Lean
corpus and its axiom gate, and the Charon/Aeneas regeneration for the extraction.
The whole surface is inventoried in a machine-readable manifest,
`verification/evidence/EVIDENCE.json`, derived deterministically from the source and
diff-checked in CI, so the counts in the repository are never stale prose but a
continuously verified artifact.

The manifest records, in a canonical order that makes it byte-reproducible, the
Lean module and theorem counts, the count of theorems whose axiom closure is
audited, the functions mechanically extracted with the hash of each generated
Lean file, and the Verus, Kani and runnable-proof totals, together with the
pinned toolchain identifiers. A continuous-integration job regenerates it and
fails the build if it differs from the committed copy, which turns every count in
this document into a checked artifact rather than an assertion. The same job
rejects any manifest reporting a nonzero `sorry` count. This is the difference
between a verification claim that can quietly rot and one the repository proves
about itself on every push.

# Evaluation and Engineering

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

# Related Work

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

# Discussion and future directions

The architecture generalizes beyond the properties currently proven. Three
directions extend it, each strengthening a different part of the proof-to-code
link.

**Widening the mechanically-extracted set.** Every function in the trusted path
is a candidate for Layer 2c. The obstacle is not the proof but the extraction
setup: a function is extractable once its module dependencies are mirrored so the
compiler can lower it, and the remaining work is mechanical. As the extracted set
grows, the hand-written Lean models for those functions become redundant and can
be retired in favor of the extracted definitions, monotonically shrinking the
transcription surface. The functions with the shallowest dependencies, the pure
validators and allocators, are the natural next targets.

**Binding the corpus to the boot attestation.** The proof-corpus root of
Definition 16 is a commitment to exactly what is proven. Feeding it as a public
input of the boot attestation of the kernel would make the boot proof state two facts:
that the image is the enrolled one, and that it is the image whose properties were
machine-checked, checkable by anyone who rebuilds the repository and recomputes
the root. This is an engineering binding across the enrollment tool, the
kernel-side verifier, and the build, proven by a boot rather than a theorem, and
it is honest about its claim: it commits the running image to its proof corpus,
it does not arithmetize the Lean checker.

**Closing the compiler gap.** The extraction reasons over the MIR of the compiler,
which removes the human transcription step but still trusts the lowering from MIR
to machine code. A verified backend in the mold of CompCert, or a translation
validator over the emitted code, would close the remaining gap, at which point the
chain from theorem to instruction would be mechanically checked end to end for the
extracted functions. This is the same frontier the verified L4 kernel C-refinement and CompCert
address, approached from the Rust side.

# Conclusion

NØNOS demonstrates that a substantial, memory-safe systems kernel can carry
machine-checked security proofs whose link to the running code is not left as an
act of faith. Runnable proofs execute the real source, Verus reasons over the
real bit-operations, and mechanical extraction lowers the MIR of the compiler into
Lean for direct proof, so a spectrum of techniques covers the trusted path,
ordered by the tightness of their link to the executable. The corpus is large,
887 admissible theorems across 120 modules, audited to the axiom with 168 flagship
closures and zero `sorry`, reproducible from a clean checkout, and inventoried in
a continuously checked manifest, and a transparent post-quantum attestation gate
enforces the proven admission discipline at runtime. The scope is narrower than
total functional correctness and is stated as such throughout. Within that scope,
every claim in this document is machine-checked over the code that runs, and the
architecture that makes this possible, a memory-safe language, a narrow trusted
path, and proofs ordered by their fidelity to the executable, is the contribution
this work makes to the design of verified systems.
