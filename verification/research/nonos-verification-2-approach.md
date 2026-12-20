# What is novel

NØNOS does not claim to out-verify that kernel on its own terms; that is not the
contribution. The contribution is a way of building a large, useful,
memory-safe system so that its security-critical behaviour is machine-checked
over the code that runs, and several elements of the approach are, as far as is
known, either new or newly combined at this scale.

**A proof-to-code spectrum, ordered by fidelity, culminating in MIR extraction.**
Most verification efforts pick a single point: an abstract model with no link to
the code, or a heroic total-correctness refinement for a minimal kernel. NØNOS
instead layers techniques by how tightly each binds to the executable, from a
source-hygiene floor, through proofs that execute the real source and bounded
model checking, to abstract Lean theorems, to Verus over the real bit-operations,
and finally to definitions lowered from the MIR of the compiler by Charon and
Aeneas and proven in Lean. The last layer removes the human transcription step
entirely: the object proved is the compiler lowering of the function that runs,
not a model a person retyped from it. Applying this Rust-verification toolchain
to live kernel functions, and organizing an entire kernel security surface
along this spectrum, is the central novelty.

**A machine-audited axiom policy, enforced continuously.** Every flagship
the complete axiom closure of theorem is computed by the proof kernel and checked in
continuous integration to contain only the three standard axioms and never the
placeholder a `sorry` introduces. A verification claim can therefore not rest on
an unproven step without failing the build. This moves the guarantee from "the
authors say it is proven" to "the proof kernel says it is proven, on every
push", at the granularity of a single theorem.

**A reproducible commitment to the proven corpus.** The proof-corpus root binds
the entire set of proven properties, under a specific toolchain, to a single
reproducible 32-byte value that refuses to form in the presence of any
unfinished proof. It is the seed of a runtime binding, described in the future
work, that would let a boot attestation commit to exactly which properties were
machine-checked of the image being booted, checkable by anyone who rebuilds the
repository.

**Verification as a runtime discipline as well as a static one.** The proven
admission rules are not merely checked once at build time; a transparent,
post-quantum attestation gate enforces them at every capsule spawn and at boot,
so the properties proven in Lean are the same discipline the running kernel
imposes on what it will execute. The static proof and the runtime check are two
faces of one rule.

**Evidence as a first-class, self-verifying artifact.** The entire verification
surface is inventoried in a machine-readable manifest generated from the source
and diff-checked in CI, so the repository carries an accurate, continuously
verified statement of exactly what it proves and how. The claims and the evidence
for them travel together and cannot drift apart.

None of these elements in isolation is the whole story; the combination, applied
to a real memory-safe microkernel that boots to a graphical desktop on real
hardware, is what is meant here by revolutionary in a field where "verified" too often
means a model no one can connect to the code.

# The system under verification

The properties in this paper are not abstract; each protects a specific mechanism
of a running system, and the mechanisms are worth stating so the theorems have a
referent.

NØNOS is a microkernel: the kernel holds only primitives, which are memory,
scheduling, interprocess communication, capabilities, and a cryptographic floor,
and every other component, including every device driver, runs in user space as a
capsule. A capsule is a signed, sandboxed program that reaches the kernel only
through system calls and holds authority only through capabilities. Because
drivers are capsules, a driver defect is contained by the same boundary that
contains any other userspace fault, and the surface the kernel must get right is
correspondingly small. This is the structural reason a focused proof effort can
cover the trusted path: the trusted path is deliberately narrow.

Authority is capability-based. A capability is an unforgeable token of the right
to perform an operation, carried as a bit in an authority word and, at the token
layer, as a signed structure bound to its holder. There is no ambient authority
and no privileged account that bypasses the check; a process can perform an
operation only if it presents a capability for it. Delegation attenuates: a
process may pass a subset of its authority to another, never a superset, which is
the content of Theorem 2. The capability algebra, the token admission, and the
delegation discipline are therefore central proof targets, because they are the
mechanism by which the system decides what any code may do.

The system is RAM-resident and keeps no mutable state on disk; a power cycle
leaves nothing behind, the ZeroState model the name refers to. This makes the
zeroization guarantee (Theorem 10s) load-bearing rather than hygienic: since
memory is the only medium that carries state across the life of a capsule, scrubbing
freed memory is what prevents the data of one tenant from reaching another.

Admission to execution is governed by a proof rather than by provenance. Every
capsule carries a transparent, post-quantum attestation of what it is and what it
may touch, and the kernel re-verifies that attestation at every spawn, before the
process is given memory; the bootloader holds the kernel to the same standard
before it jumps. There is no unsigned path to execution and no build-time switch
that disables the check on the shipping image. The attestation gate and its
proof body are the subject of a dedicated section below, and the boundary,
allocator, loader and driver-admission theorems are precisely the invariants that
must hold for the code admitted through that gate to behave as the attestation
promises.
