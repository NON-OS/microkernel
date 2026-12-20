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
