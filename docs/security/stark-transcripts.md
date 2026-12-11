# STARK transcripts: why the two transcripts of the kernel profile are sound

This page is for someone checking a claim: that the kernel attestation
profile in `stark-attest` stays sound although its FRI low-degree test runs
in a transcript of its own, separate from the STARK transcript that binds
the context of the proof. Parts (b) and (c) are written arguments, reviewed by
hand. Part (a) is also stated and proved in Lean, with the hash as a
parameter: `formal/Formal/Stark/Transcript.lean`.

Code: `stark-attest/crates/stark-core/src/air/verify_ext.rs` (the STARK
transcript, `"NONOS-STARK-EXT"`), [`stark-attest/crates/stark-core/src/fri_ext/prove.rs:46`](../../stark-attest/crates/stark-core/src/fri_ext/prove.rs#L46 "transcript") and
[`stark-attest/crates/stark-core/src/fri_ext/verify.rs:54`](../../stark-attest/crates/stark-core/src/fri_ext/verify.rs#L54 "transcript") (the FRI transcript, `"NONOS-STARK-FRI-EXT"`),
[`stark-attest/crates/stark-core/src/transcript.rs`](../../stark-attest/crates/stark-core/src/transcript.rs) (absorb, squeeze, grind). Parameters:
[`stark-attest/crates/stark-core/src/attest_params.rs`](../../stark-attest/crates/stark-core/src/attest_params.rs). Numbers: `bench/soundness.json` and
`examples/soundness_table.rs`.

## The two transcripts

```mermaid
sequenceDiagram
    participant S as STARK transcript
    participant F as FRI transcript
    S->>S: absorb context hash, trace root
    S->>S: draw composition coefficients
    S->>S: absorb composition root, draw z
    S->>S: absorb OOD frame, draw DEEP coefficients
    Note over S,F: the DEEP codeword is fixed by the above; its root is fri.roots[0]
    F->>F: per layer: absorb root, draw beta
    F->>F: absorb final layer, check PoW, draw FRI positions
    S->>S: absorb fri.roots[0], draw DEEP positions
```

The STARK transcript absorbs the context, the trace and composition roots
and the OOD frame before it draws the DEEP coefficients and `z`. The DEEP
codeword `D` the prover commits is then determined: `fri.roots[0]` is its
root. FRI runs over `D` in its own transcript, seeded only by its layer
roots. The STARK transcript then absorbs `fri.roots[0]` and draws the DEEP
positions, where it checks `D` against the trace and composition openings.

## (a) Why the challenges of FRI need not absorb the context

The job of FRI is one claim about one committed function: `D`, the function under
`fri.roots[0]`, is close to a polynomial of degree below the bound. That claim
says nothing about the context. The context reaches `D` earlier. It is
absorbed before the trace root, so the composition coefficients, `z` and the
DEEP coefficients all depend on it, and `D` is a combination of the trace
and composition with those coefficients. A proof built for one context and
replayed under another meets different coefficients and a different `z`, so
the `D` it committed no longer passes the DEEP checks.

The challenges of FRI must be unpredictable to a prover who has fixed the
function being tested. Each `beta` is drawn after the root of the layer it
folds, and the positions after every root and the final layer. Because the
first root is `D`, the transcript of FRI is bound to `D`, and through `D` to
everything that fixed it. Absorbing the context again inside FRI would add
nothing the binding of `D` does not already carry.

What this does not cover: if two different contexts could ever produce the
same `D` (the same coefficients and `z`), FRI could not tell them apart.
That needs a collision in keccak256, the hash of the transcript, and is the same
assumption the single-transcript construction makes.

In Lean: `context_bound` proves that two different contexts whose STARK
transcripts reach one state, the state that fixes the coefficients, `z` and
the DEEP codeword, give a keccak256 collision; `fri_root_bound` proves the
same of two FRI runs with different first roots. `verify_ext` absorbs the
context only when it is non-empty, so the transcript of the empty context is one
step shorter; the theorem covers that case too, because the step after the
trace root is a squeeze, not a digest. Not covered: different states can
give one 8-byte challenge by chance, which is the event part (b) counts.

## (b) The soundness error with independent query sets

There are two query sets: `n_q` FRI positions from the FRI transcript and
`n_q` DEEP positions from the STARK transcript (`n_q = N_QUERIES = 32`). A
false statement survives only if `D` is either far from low degree, which
FRI must miss at all its positions, or close to a low-degree function other
than the true DEEP quotient, which the DEEP checks must miss at all theirs.
The error is therefore at most the larger of the two per-set errors plus
the commit-phase terms. It is not the error of `2 n_q` queries, because
the two sets test different failures. Each set gives `n_q` times its
per-query bits, and no more.

Positions are drawn with replacement (`challenge_index` masks a squeezed
word to the power-of-two domain), so a set can repeat a position. The bound
above counts draws, not distinct positions, and needs no correction.

The per-query bits depend on the decoding regime. `bench/soundness.json`
records 29.2 provable bits under unique decoding (the DEEP set) and 128
conjectured; the
Johnson bound and the commit-phase caps for other parameters are in
`examples/soundness_table.rs`. The provable figure is an open release risk
(SC-7 in `docs/release/0.9.4/security.md`).

## (c) The proof-of-work grinding bound

Before the FRI positions are drawn, the prover must find a nonce that gives
the FRI transcript `GRIND_BITS = 16` leading zero bits (`Transcript::grind`),
mixed in before the first position is squeezed. A prover who retries the
FRI transcript to find favourable positions pays about `2^16` hashes per
attempt, so the query error of FRI gains 16 bits against an attacker bounded by
work.

The DEEP positions have no proof-of-work of their own. A prover can obtain
new DEEP positions only by changing what the STARK transcript absorbed
before them: the trace, its composition, or `D`. Each attempt costs a fresh
commitment to a new trace, not one hash. With `2^k` such attempts the DEEP
the error of set grows by `k` bits. `bench/soundness.json`, generated by
`examples/kernel_soundness.rs`, gives each set separately with grinding on
the FRI set only, and the figure of the profile as those of the weaker set: 29.2
provable bits under unique decoding and 56.9 under Johnson, both held by
the DEEP set. An earlier record added grinding to both sets as one total
and gave 45.2.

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
