---
title: "Machine-Checked Security Verification of the NØNOS Microkernel"
subtitle: "A Layered Refinement Architecture from Lean Specifications to Mechanically-Extracted MIR, with a Transparent Post-Quantum Attestation Gate"
author: "NØNOS Contributors"
date: "2026"
abstract: |
  This paper presents the verification architecture of NØNOS, a capability-based,
  RAM-resident microkernel written in Rust. Rather than claim total functional
  correctness, NØNOS proves a focused set of security-critical properties and,
  proves them over the code that actually runs. The architecture is
  layered by the strength of the proof-to-code link: a source-hygiene floor;
  runnable proofs that execute the real kernel source through Rust path
  inclusion; bounded model checking with Kani; a specification corpus of 887
  machine-checked Lean theorems across 120 modules with zero `sorry`; a Verus
  refinement over the real Rust bit-operations; and, strongest, a mechanical
  extraction in which real kernel functions are lowered from the MIR that the
  compiler produces (via Charon) into pure Lean definitions (via Aeneas), with
  theorems proven directly on those extracted definitions. Every flagship
  the axiom closure of theorem is machine-audited to contain only the three standard
  axioms of Lean and never the placeholder that a `sorry` would introduce. A
  transparent, post-quantum STARK gate re-verifies the attestation of each capsule at
  spawn and the measurement of the kernel at boot; the whole verification surface
  is summarized in a reproducible, CI-checked evidence manifest. It gives the
  formal statements of the load-bearing theorems, the semantics of the
  extraction pipeline, and an honest account of what is and is not established.
---

# Introduction

A proof is only as strong as the distance between the object proved and the
object executed. A system that carries a formal model and proves theorems about
that model has established something real about the model; whether the running
implementation *refines* the model is a separate question, and for most systems
that advertise "formal verification" it is a question left unanswered. That
unproven gap is precisely where defects survive.

The gold standard for closing the gap totally is the verified L4 kernel of Klein et al. [@klein2009], which
proves full functional correctness of a minimal C kernel in Isabelle/HOL and
proves that the compiled C refines the abstract specification. NØNOS makes a
deliberately different trade. It does not attempt total correctness of a large
system. Instead it (i) fixes a set of *security-critical* properties, (ii)
proves them over the *real source*, and (iii) builds on a memory-safe language,
eliminating by construction the class of spatial and temporal memory-corruption
defects that dominate the proof obligations of a C kernel. The contribution of this
paper is the *architecture* by which the second point is achieved: a spectrum of
proof techniques ordered by the tightness of their link to the running code,
culminating in mechanical extraction of the intermediate of the executable
representation.

All quantitative claims in this document are machine-derived from the source
tree and continuously checked in CI against a committed evidence manifest
(§7); at the time of writing the Lean corpus comprises **887 theorems across
120 modules with zero `sorry`**, of which **168** are axiom-profiled; **7**
kernel functions are mechanically extracted from real MIR; **5** Verus source
files, **65** Kani harnesses, and **32** runnable proof crates exercise the real
code.

# Motivation: why NØNOS exists

Modern operating systems decide what to trust the wrong way. They trust code by
where it came from: a package signed by a vendor, a binary in a root-owned
directory, a process started by the right user. Provenance is a proxy for
trustworthiness, and it is a poor one. It says nothing about what the code will
do, and it fails exactly when it matters, when an attacker controls the
provenance. Every privilege-escalation chain, every supply-chain compromise, and
every driver that turns a peripheral into a foothold is a failure of
provenance-based trust. The response of the industry has been to add more layers of
the same idea: more signatures, more sandboxes, more allowlists, each trusting
the layer below by where it sits rather than by what it is.

NØNOS begins from a different premise: a program should be admitted to execution
only if it can *prove* what it is and what it may touch, and the system should
*verify* that proof, mechanically, before it runs and every time it runs. This
turns trust from a property of origin into a property of demonstration. There is
no ambient authority, no privileged account that bypasses the check, and no
build-time switch that disables it on the shipping image. Authority is held only
as capabilities and flows in one direction, downward from a root the reader can
inspect, attenuating at every hop. The result is a system whose security posture
is not a policy layered on top but a consequence of its construction.

Three commitments follow from that premise, and they are the reason the system
is shaped as it is. First, the trusted computing base is made small on purpose:
the kernel holds only primitives, and every driver is a userspace capsule behind
the same boundary as any other program, so the surface that must be correct is
narrow enough to prove. Second, the implementation language is memory-safe, which
removes by construction the largest historical class of kernel defects, the
spatial and temporal memory-corruption bugs that the proof of a C kernel must labor to
exclude, so the proof effort can be spent on the properties that remain. Third,
the system keeps no mutable state on disk and leaves nothing behind at power-off,
the ZeroState model, so that the medium which carries state across a program
life, memory, is the one place a residue could survive, and scrubbing it closes
the leak.

The deeper motivation is that a security claim should be checkable by a
skeptic, not accepted on the authority of the people who make it. The industry
is full of systems described as secure, hardened, or even formally verified,
whose claims cannot be reproduced, whose proofs are decoupled from the running
code, or whose theorems are left unfinished behind a placeholder. NØNOS is built
so that every claim in this document can be reproduced from a clean checkout by a
reader who trusts none of the authors, and so that the claims cannot silently
decay: they are continuously re-checked, and the numbers are a machine-verified
artifact rather than a sentence in a slide deck. This is the "why". The rest of
the paper is the "how".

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

# Preliminaries and Notation

Write $\mathbb{B} = \{\bot, \top\}$ for the Booleans and $\mathbb{N}$ for the
naturals. A machine word of width $w$ is an element of $\mathbb{Z}_{2^w}$; the paper uses
$w = 64$ for addresses and treat words as elements of $\mathbb{N}$ bounded by
$2^{w}$, making overflow explicit. For $x \in \mathbb{N}$ and bit index
$i \in \mathbb{N}$, $\mathrm{testBit}(x, i) \in \mathbb{B}$ denotes the $i$-th
bit of the binary expansion of $x$; bitwise disjunction, conjunction and the
two-power are written $\lor$, $\land$ and $2^{i}$ in the usual way, lifted to
words. Page granularity is $P = 4096$; the page base of an address is
$\lfloor x \rfloor_P = x - (x \bmod P)$.

The Lean development is *core-only*: it depends on no external mathematical
library, so any conforming Lean 4 kernel checks it and no theorem can rest on an
unintended lemma. A Lean theorem $T$ has an **axiom closure** $\mathrm{Ax}(T)$,
the set of axioms its proof term depends on, directly or through other theorems,, computable by the kernel
itself. Write $\mathcal{S} = \{\mathsf{propext}, \mathsf{Classical.choice},
\mathsf{Quot.sound}\}$ for the three standard axioms of the logic of Lean. A `sorry`
anywhere in a proof introduces the distinguished axiom $\mathsf{sorryAx}$ into
the closure.

**Definition 1 (Soundness policy).** A theorem $T$ is *admissible* iff
$\mathrm{Ax}(T) \subseteq \mathcal{S}$. In particular $\mathsf{sorryAx} \notin
\mathrm{Ax}(T)$, so every admissible theorem is fully proven.

The build gate `AxiomProfile.lean` enumerates the flagship theorems and prints
each $\mathrm{Ax}(T)$; CI rejects any run in which admissibility fails.

<!-- The paper continues in the part files below, which build.sh passes to pandoc in order. -->

Continued in: [The verification architecture and the specification corpus](nonos-verification-2-architecture.md); [The specification corpus, continued](nonos-verification-3-corpus.md); [Mechanical extraction](nonos-verification-4-extraction.md); [Attestation, axioms, evaluation and scope](nonos-verification-5-attestation.md); [Appendices and references](nonos-verification-6-appendices.md).
