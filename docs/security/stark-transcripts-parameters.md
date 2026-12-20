# STARK transcripts: the NOX parameters, and what NOX does instead

This page derives the parameters of the NOX profile and says how the NOX profile chains one transcript instead of two.

## The parameters of the NOX profile, derived

The release set the target for any verifier that releases funds: at least
100 provable bits under the Johnson bound, the commit-phase error included,
and at least 128 conjectured (SC-7). With the code rate `rho = 2^-b`, `q`
query positions, `g` grinding bits and the Johnson parameter `m = 3`:

- per query, provable: `b/2 - log2(1 + 1/(2m))`, that is `b/2 - 0.222`;
- query phase, provable: `q * (b/2 - 0.222) + g`;
- commit phase, provable: `-log2((m + 1/2)^7 n^2 / (2 rho^(3/2) |F|))` over the
  largest domain `n`, with `|F|` the challenge field;
- conjectured: `q * b + g`, capped by `log2 |F|`.

With `Fp2` challenges (`|F| ~ 2^128`) the commit phase caps the provable
figure near 78 bits at any query count (`examples/soundness_table.rs`), so
the target is out of reach. The NOX profile draws its challenges from `Fp4 =
Fp2[Y]/(Y^2 - u)` ([`stark-attest/crates/stark-core/src/field/fp4.rs:17`](../../stark-attest/crates/stark-core/src/field/fp4.rs#L17 "Fp4")), about `2^255` elements. `Y^2 - u` is
irreducible because `N(u) = -7` is a non-residue modulo `p`, so `u` is not a
square in `Fp2`. The existing `Ext2` tower (`X^2 = 7`) cannot serve, since
`7` is a square in `Fp2`.

[`stark-attest/crates/stark-core/src/nox_params.rs:29-37`](../../stark-attest/crates/stark-core/src/nox_params.rs#L29-L37 "N_QUERIES") takes `q = 32`, `b = 6`, `g = 16`, domains up to `2^24`:

| Quantity | Bits |
|---|---|
| per query, Johnson | 2.78 |
| query phase without grinding, `32 * 2.78` | 88.9, below the target |
| query phase, `32 * 2.78 + 16` | 104.9 |
| commit phase at `n = 2^24`, `Fp4` | 186.3 |
| provable, the smaller | 104.9 (88.9 without grinding) |
| conjectured, `32 * 6 + 16` | 208 |

The target is met only with the 16 grinding bits, which the target allows;
`bench/soundness-nox.json` records both figures. The module tests
recompute these from its constants and fail the build
below 100 provable or 128 conjectured; they run on every push. The cost in
proof size and gas is measured once the profile prover and the on-chain
verifier exist, on a build within the 24,576-byte limit, calldata included.
Until a build meets the target, SC-7 stays open and the verifier cannot
release funds.

## What the NOX profile does instead

The NOX profile (E-7) chains one transcript: profile id and label, context,
roots, OOD frame, then the FRI roots, betas, final layer and proof-of-work,
and draws one set of positions that both the DEEP checks and FRI open.
Grinding then covers both checks, and each position is opened once. The
kernel profile is unchanged and held byte for byte by
`tests/golden_kernel_trailer.rs`.
