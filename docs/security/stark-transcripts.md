# STARK transcripts: why the two transcripts of the kernel profile are sound

This page is for someone checking a claim: that the kernel attestation
profile in `stark-attest` stays sound although its FRI low-degree test runs
in a transcript of its own, separate from the STARK transcript that binds
the context of the proof. It is a written argument, reviewed by hand, not a
machine-checked proof; stating part (a) in Lean is open.

Code: `stark-attest/crates/stark-core/src/air/verify_ext.rs` (the STARK
transcript, `"NONOS-STARK-EXT"`), `src/fri_ext/prove.rs` and
`src/fri_ext/verify.rs` (the FRI transcript, `"NONOS-STARK-FRI-EXT"`),
`src/transcript.rs` (absorb, squeeze, grind). Parameters:
`src/attest_params.rs`. Numbers: `bench/soundness.json` and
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
records 45.2 provable bits under unique decoding and 128 conjectured; the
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
the error of set grows by `k` bits. The figures in `soundness.json` add the
grinding bits to the query error as one total; read with this page, they
hold for the FRI set, and the bits of the DEEP set stand without them.

## What the NOX profile does instead

The NOX profile (E-7) chains one transcript: profile id and label, context,
roots, OOD frame, then the FRI roots, betas, final layer and proof-of-work,
and draws one set of positions that both the DEEP checks and FRI open.
Grinding then covers both checks, and each position is opened once. The
kernel profile is unchanged and held byte for byte by
`tests/golden_kernel_trailer.rs`.
