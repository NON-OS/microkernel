## A worked proof: the user and kernel boundary

The value of the extraction is clearest on a single function. The kernel copies
bytes across the user and kernel boundary only after clearing the request
through `check_range`, whose source is a sequence of guards over a `u64` address
and a `usize` length. Charon lowers it and Aeneas produces a Lean definition
whose shape is the source control flow: a null test, a size-cap test against
$2^{26}$, a zero-length short circuit, a checked addition of the address and the
length less one, and, when that addition does not overflow, a comparison of the
last byte against the user ceiling $U$ followed by two applications of the page
mask $x \mapsto x \land \overline{P - 1}$.

Theorem 12 states the admission condition of this extracted function exactly, as
a biconditional, and further identifies it with the abstract predicate
$\mathrm{Isolation.Accepts}$. The proof is a decision-tree walk that mirrors the
source: at each guard it establishes which branch the hypotheses force and
carries the arithmetic forward with a linear-arithmetic decision procedure. The
page mask is the one step that is not linear, and it is handled by observing
that $x \land \overline{P - 1} = \lfloor x \rfloor_P \le x$, so an accepted
range whose last byte is at most $U$ has a masked end also at most $U$. The
consequence, Theorem 4 restated over the extracted code, is that no address the
copy touches can escape user space. There is no model between this theorem and
the bytes the kernel moves; the theorem is about the compiler lowering of
the function that moves them.

## Proof methodology and the axiom audit

Three techniques recur across the corpus and are worth naming, because they are
what make the proofs both true and auditable.

**Characterization lemmas.** A validator with several guarded exits is first
proven to satisfy a single lemma that names, as a conjunction, every fact an
accepted input enjoys. The individual safety theorems are then short corollaries
that project one conjunct. `DmaMap`, `IrqBind` and `ElfPhdr` are each organized
this way, so the branch analysis is done once and the security consequences read
off it. This keeps the delicate part of each proof in one place and makes the
theorems that a reader cares about trivial to check against the lemma.

**Structural and fuel-bounded induction.** Allocators and scanners are proven by
induction. The lowest-free-descriptor allocator is modelled as a bounded upward
scan and its guarantee, that the returned descriptor is the least free one at or
above the floor, is an induction over the scan whose inductive step is the
observation that everything below the result was occupied. The syscall router is
proven by induction over the ordered list of handler groups, establishing that
the first group to claim a number decides the result and that appending a new
subsystem cannot capture a number an existing one already owns.

**Refinement.** Where an abstract theorem is the clean statement and the concrete
code carries extra structure, a refinement theorem connects them. Theorem 6 is
the archetype: the four-branch bootloader check, with its trust gating, is proven
to accept exactly what the abstract monotone-floor predicate accepts, so the
abstract no-rollback theorem lands on the real control flow. Verus (Layer 2b) and
the Aeneas extraction (Layer 2c) are the two mechanized forms of the same
discipline, one over the Rust semantics and one over the MIR of the compiler.

The audit that ties these together is the axiom profile. The kernel of Lean can
compute, for any theorem, the exact set of axioms its proof term depends on. The
project enumerates its flagship theorems in a single file and prints that set for
each, and the continuous-integration gate rejects any run in which a set contains
$\mathsf{sorryAx}$ or any axiom outside $\mathcal{S}$. A claimed theorem cannot,
therefore, silently rest on an unproven step: the placeholder that a `sorry`
would introduce is exactly the axiom the gate forbids. This is a mechanical
property of the proof terms, not a review convention, and it is the reason the
corpus can be trusted at the granularity of a single theorem.
