# The AIR engine: trace layout, proofs and reproduction

This page gives the trace layout, what is proven and what is wired, and how to reproduce the results.

## Trace layout

`Wired` stacks the regions in the first half of the trace and runs the grand
product over the region span, pinned to one at the midpoint checkpoint. For the
whole-proof monolith over two queries (each an opening plus a fold):

```
              col 0      col 1  col 2   ...        col W  (= z, the running product)
 row
   0  open_0  leaf[0]    ...                        z
  ..                (Merkle-path region, width WIDTH)
  16  fold_0  beta_0     a_0    b_0                  z
  17          beta_1     a_1    b_1                  z
  ..                (in-circuit fold, width 3)
  24  open_1  leaf[0]    ...                        z
  40  fold_1  beta_0     a_0    b_0                  z
  ..
  47                (regions end; rows 48..63 padding, product carried)
  64  ...     0          0      0                    1   <- checkpoint z = 1 at span
  ..                (inert tail to 2*span, final row free)
```

The region rows are rounded up to a power of two (the `span`); the grand product
accumulates over the span and is pinned to one at row `span`, so a broken cycle
leaves it not equal to one there.

Each wired cell is numbered `row * k + j` for the `j`-th wired column
(`wired_cols = [0, 1]` here, `k = 2`), and `sigma` permutes those numbers; cells
in one cycle are forced equal. The wirings are:

- per query, opening to fold: `open_q.leaf[0]` (col 0) is wired to `fold_q.a`
  (col 1), so the fold folds exactly the value the opening committed;
- across queries, the shared challenge: `fold_q.beta[m]` (col 0) is wired, for
  every layer `m`, into one cycle over all queries, so every query folds on the
  same challenge set.

`stark_prove` then produces one proof; `stark_verify` checks it. A fold that
runs on a value its opening did not commit, or on a challenge set another query
did not share, breaks a cycle: the running product no longer closes to one at
the checkpoint, and the proof is rejected.

## What is proven, and what is wired

The monolith proves, in one STARK, for every query at once:

- **openings are committed** - each opened value verifies as a Poseidon Merkle
  path to the committed root (the `MultiMembership` region),
- **folds are consistent** - each `v = (a + b)/2 + beta * (a - b)/(2x)` holds and
  reaches the committed final layer (the `TraceFold` region),
- **the fold used the opened value** - `open_q.leaf[0] = fold_q.a`, by wiring,
- **all queries share one challenge set** - `fold_q.beta[m]` equal across `q`, by
  wiring.

The honesty boundary worth stating plainly:

1. The shared challenge set is currently **wired-equal** across queries, not yet
   **proven-derived** from the transcript. The monolith proves every query used
   *one* set; it does not yet prove that set is the Fiat-Shamir squeeze of the
   committed roots. Closing this is a single region substitution: source the
   betas from the in-circuit transcript region (`FriTranscript`, whose
   `beta_rows()` already places each squeezed challenge in column zero) instead
   of from a common witness, and wire `beta_rows() -> fold.beta`. The wiring
   machinery is unchanged; only the source region changes.

2. As with any STARK here, Fiat-Shamir is sound in the random-oracle model
   (BLAKE3 / Poseidon as the oracle), the FRI soundness bound is assumed rather
   than proven, and the rate `1/2` with the query count sets the security margin.
   See `../README.md` for that boundary in full.

## Reproduce

The host proofs run the whole pipeline on real code, honest and dishonest:

```sh
cd userland/stark_proofs
cargo test --release       # the fused, wired, fold, and monolith proofs
```

The monolith checks are `the_whole_fri_verification_is_one_stark` and its two
rejection cases (`the_monolith_rejects_an_uncommitted_fold`,
`the_monolith_rejects_a_split_challenge_set`), plus the per-query verifier and
the multi-query fan-out that build up to them.
