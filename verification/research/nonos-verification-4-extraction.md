# Mechanical Extraction: From MIR to Lean

The layers of §4 state and prove properties of Lean models; the remaining gap is
the fidelity of each model to the Rust it transcribes. Layer 2c removes that
transcription step for selected functions.

## The pipeline

Let $f$ be a Rust function. The Rust compiler lowers $f$ to MIR, a control-flow
graph over typed places. **Charon** [@charon] reads the MIR of the compiler and
emits it as LLBC, a serialized, borrow-resolved low-level representation.
**Aeneas** [@aeneas] translates LLBC into a pure, total functional program in
Lean, modelling machine integers as bounded scalars in a `Result` monad that
makes overflow and failure explicit, and modelling the `?` operator as an
explicit control-flow branch. Write $\llbracket f \rrbracket$ for the resulting
Lean definition. Because the input is the compiler MIR and not a human
transcription, $\llbracket f \rrbracket$ *is* the function, up to the (published,
audited) semantics of Charon and Aeneas.

The extraction crates under `verification/extraction/` include the real `src/`
files unmodified via `#[path]`; nothing is copied. The generated Lean is
regenerated in CI and diffed against the committed artifact, so it cannot
silently diverge from the source.

## Theorems on the extracted definitions

**Theorem 11 (Extracted revocation confinement;
`NonosExtraction.extracted_remove_confines`).** Let
$\llbracket \mathrm{remove\_capability} \rrbracket$ be the Aeneas extraction of
the kernel real capability-clear function. For any word $b$, capability $c$
and index $x$, if the extracted function yields $r$ then
$$
  \mathrm{Grants}(\mathrm{caps}(r), x)
  \;\Longrightarrow\;
  \mathrm{Grants}(\mathrm{caps}(b), x),
$$
i.e. the *real* revoke never grants a capability the input lacked. The proof
proceeds through `remove_capability_spec`, which shows the extracted definition
computes exactly $b \land \overline{2^{c}}$ over 64-bit words, connecting the
executed bit-operation to the abstract lattice.

**Theorem 12 (Extracted boundary check; `NonosExtraction.check_range_spec`).**
The Aeneas extraction of `check_range` never fails, and accepts a non-empty copy
of length $\ell$ at address $a$ *exactly* when
$$
  a \neq 0 \;\wedge\; \ell \neq 0 \;\wedge\; \ell \le 2^{26}
  \;\wedge\; a + (\ell - 1) \le U,
$$
and the accepted result equals the abstract admission predicate
$\mathrm{Isolation.Accepts}(a, \ell)$ (`check_range_accepts_iff`). The proof
tracks the extracted control flow through the checked addition (whose overflow
case is handled explicitly) and the two-power page mask.

**Theorem 13 (Extracted W^X encoder;
`NonosExtraction.extracted_no_wx_page`).** The Aeneas extraction of the kernel
page-permission encoder never emits a page-table entry that is simultaneously
writable and executable.

**Theorem 14 (Extracted MSI-X flag gate;
`NonosExtraction.Irq.unsupported_flags_rejected`).** The Aeneas extraction of
`validate_msix_request` refuses, with `UnsupportedFlags`, any request whose flag
word sets a bit outside the known set, before consulting any device state.

Where Aeneas models a `core`-library method as an opaque axiom (for instance
`Option::ok_or`), that axiom appears in the closure and is documented; it is a
faithful stand-in for the standard method, not a `sorry`, and is disjoint from
$\mathsf{sorryAx}$.

## The scalar and control-flow model

Aeneas does not translate Rust into a partial imperative language; it produces a
total functional program, and this shapes how the theorems are stated. Machine
integers become bounded scalars carrying their bit width, and every operation
that can overflow or fail returns a value in a result monad
$\mathsf{Result}\,\tau = \mathsf{ok}\,\tau \mid \mathsf{fail} \mid \mathsf{div}$.
An addition is therefore not $a + b$ but a computation that either yields
$\mathsf{ok}(a + b)$ when the sum fits the width or $\mathsf{fail}$ when it does
not, and the extracted function is a monadic bind over these steps. The checked
addition inside `check_range` appears in the extracted Lean exactly as this
branch, and Theorem 12 is proven by discharging both arms: the overflow arm
cannot yield an accepted range because it routes to an error, and the in-bounds
arm carries the arithmetic that the page mask then confines. Nothing about the
overflow behaviour is assumed; it is present in the extracted definition and
reasoned about.

The `?` operator, which Rust uses to propagate errors, becomes an explicit match
on a control-flow value with `Continue` and `Break` constructors. A proof over an
extracted function that uses `?` is therefore a proof over that match, and the
early-return semantics are visible rather than hidden. Borrows are resolved by
Charon before Aeneas sees the program, so the Lean carries no lifetime
machinery; what remains is a pure function of its inputs, which is the ideal
object for a theorem.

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
