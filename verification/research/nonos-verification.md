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


Continued in: [What is novel, and the system under verification](nonos-verification-2-approach.md); [Preliminaries and the verification architecture](nonos-verification-2-architecture.md); [The specification corpus: delegation, the boundary and anti-rollback](nonos-verification-2-lean-access.md); [The specification corpus: the broker, the loader, resources and memory](nonos-verification-2-lean-resources.md); [The specification corpus, continued](nonos-verification-3-corpus.md); [Mechanical extraction](nonos-verification-4-extraction.md); [A worked proof and the proof methodology](nonos-verification-4-worked-proof.md); [Attestation, axioms and reproducibility](nonos-verification-5-attestation.md); [Evaluation, threat model and related work](nonos-verification-5-evaluation.md); [Discussion and conclusion](nonos-verification-5-future.md); [Appendices and references](nonos-verification-6-appendices.md).
