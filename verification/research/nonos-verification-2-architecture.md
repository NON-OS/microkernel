# Preliminaries and notation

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
the set of axioms its proof term depends on, directly or through other theorems, computable by the kernel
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


# The verification architecture

The layers below are ordered by the strength of the proof-to-code link, weakest
first. Each is re-checked on every push.

**Layer 0 (hygiene).** A static gate scans all production Rust under `src/` and
`userland/` and rejects panic paths (`unwrap`, `expect`, `panic!`), stub macros,
and dead-code markers. This is not a correctness proof; it is a machine-enforced
invariant that the production surface contains no panic path and no stubbed
logic.

**Layer 1 (runnable proofs over real source).** Host crates include the actual
kernel and capsule source unmodified through Rust `#[path]` mechanism and
execute it under `cargo test`, asserting concrete guarantees: VFS store and
path-canonicalization invariants, protocol-codec robustness against hostile
input, caller-attestation rejecting impersonation, and differential and random
fuzz proofs establishing that parsers neither panic nor violate invariants over
millions of inputs. Cryptographic primitives are checked against published
known-answer vectors (FIPS 180-4, FIPS 202, RFC 8439, RFC 8032, and others),
each with tamper rejection.

**Layer 1b (bounded model checking).** Kani harnesses exhaustively check
functions over all inputs within a bound; notably, the untrusted
attestation-trailer deserializer is proven *total*, i.e. it terminates without
panic on every input up to the bound.

**Layer 2 (Lean specification).** The abstract security theorems (§4).

**Layer 2b (Verus refinement).** SMT-checked proofs over the real Rust
semantics that the bit-level implementation satisfies the Lean specification
(§5).

**Layer 2c (mechanical extraction).** Real functions lowered from compiler MIR
into Lean and proven there (§5), the tightest link.
