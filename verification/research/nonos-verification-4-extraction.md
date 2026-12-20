# Mechanical extraction: from MIR to Lean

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
