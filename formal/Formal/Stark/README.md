# STARK theorems in Lean

The Lean statements behind the STARK claims that the release notes and the
NOX threat model cite. Every theorem here is checked by `lake build` in
`formal/`, and `formal/scripts/check_axioms.sh` holds its axiom closure to
The standard axioms of Lean in CI. Nothing here uses `sorry`, `admit` or an axiom
of its own.

## What none of them covers

- **Zero knowledge.** No theorem here says a proof hides the witness.
- **The hash.** keccak256 is a parameter. `Transcript.lean` assumes nothing
  of it and gives a collision as its conclusion. The bit counts treat every
  challenge as uniform, which is the random-oracle model. Neither is a
  statement about keccak256 itself.
- **Grinding.** The proof-of-work bits count against a prover limited to
  about `2^g` hash evaluations per attempt. They are work, not information.
- **The code.** These are statements about the protocol and its
  parameters. They are not a proof that the Rust verifier in NON-OS/STARKs
  implements that protocol.

## Transcript binding (`Transcript.lean`)

The two transcripts of the kernel attestation profile, as mix chains over one
hash `H` of labels, context bytes and `(tag, state, data)` mixes.

| Theorem | Statement | Axioms |
|---|---|---|
| `chain_collision` | Two different step lists from one label that end in one state give a collision of `H`, whatever their lengths. | standard |
| `context_bound` | Two different contexts whose STARK transcripts reach one state give a collision, including an empty context, which `verify_ext` does not absorb. | standard |
| `context_bound_cf` | With `H` collision-free, one STARK transcript state means one context. | standard |
| `fri_root_bound` | Two FRI transcripts with different DEEP codeword roots that reach one state give a collision. | standard |

Not covered: different states can still give one 8-byte challenge by
chance. That is the random event part (b) of
`docs/security/stark-transcripts.md` counts.

## Soundness bits for proof format 8 (`Soundness.lean`)

The constants are those of `spec/format8/params.txt` in NON-OS/STARKs
(a612765). The rule is ethSTARK v1.2 Theorem 5 with the BCIKS20 Johnson
line bound. Each error is a fraction of natural numbers, with half powers
of two bounded from above (`sqrt2_le`, `inv_sqrt2_le`), and is compared
with `2^-t` after cross-multiplying.

| Theorem | Statement | Axioms |
|---|---|---|
| `format8_sum_100` | At the caps (`N = 2^22`, six folds, 1024 composition terms, degree 16, `2^19` rows), six folds, DEEP, the query round, composition and out-of-domain err at most `2^-100` in total. | none |
| `format8_sum_tight` | That total is not at most `2^-101`. | none |
| `format8_sum_all` | Every instance within the caps errs at most `2^-100` in total. | propext |
| `format8_provable_100` | Fold, DEEP and query each err at most `2^-100` at the caps. | none |
| `format8_fold_120`, `format8_deep_123` | The fold round errs at most `2^-120` and the DEEP round at most `2^-123`. | none |
| `format8_query_tight` | The query round does not reach `2^-101`, so it is the round that binds. | none |
| `fallback_provable_100` | The `b = 6` fallback gives each round at least 100 bits. | none |

`formal/scripts/check_format8.py` holds `format8` and `format8Caps` to
`params.txt` in CI, at a6127654 and at the revision `Cargo.lock` pins. It
prints SKIPPED when the pinned revision has no `params.txt`.

Not covered: the round rule itself (ethSTARK, BCIKS20) is taken from the
literature, not proved here. The bound is "provable" in the sense those
papers give it, with grinding counted as work.

## Query indices (`IndexBias.lean`, `Hybrid.lean`)

| Theorem | Statement | Axioms |
|---|---|---|
| `IndexBias.count_eq` | Exactly `M / N` values below `M` reduce to each index mod `N`, plus one for the `M % N` smallest indices. | standard |
| `IndexBias.sd_le` | A uniform value below `M` reduced mod `N` is within `N/(2M)` of uniform. | standard |
| `IndexBias.sd_zero` | When `N` divides `M` it is exactly uniform. | standard |
| `IndexBias.mask_uniform` | The low `bits` bits of a uniform 64-bit word, format 8 query index, are exactly uniform. | standard |
| `Hybrid.hybrid` | `q` independent draws are within `q` times one draw statistical distance of `q` uniform draws. | standard |

Not covered: that the squeezed word is uniform. That is the random-oracle
model again.

"Standard" means a subset of `propext`, `Classical.choice` and
`Quot.sound`. The exact closure of each theorem is printed by
`formal/Axioms.lean`.
