# STARK transcripts: the three arguments

This page holds the three arguments: (a) the FRI challenges need not absorb the context, (b) the soundness error with independent query sets, and (c) the bound of the proof-of-work grinding.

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

In Lean: [`context_bound`](../../formal/Formal/Stark/Transcript.lean#L102 "context_bound") proves that two different contexts whose STARK
transcripts reach one state, the state that fixes the coefficients, `z` and
the DEEP codeword, give a keccak256 collision; [`fri_root_bound`](../../formal/Formal/Stark/Transcript.lean#L140 "fri_root_bound") proves the
same of two FRI runs with different first roots. `verify_ext` absorbs the
context only when it is non-empty, so the transcript of the empty context is one
step shorter; the theorem covers that case too, because the step after the
trace root is a squeeze, not a digest. Not covered: different states can
give one 8-byte challenge by chance, which is the event part (b) counts.

## (b) The soundness error with independent query sets

There are two query sets: `n_q` FRI positions from the FRI transcript and
`n_q` DEEP positions from the STARK transcript (`n_q = N_QUERIES = 32`,
[`N_QUERIES`](../../stark-attest/crates/stark-core/src/attest_params.rs#L41 "N_QUERIES")). A
false statement survives only if `D` is either far from low degree, which
FRI must miss at all its positions, or close to a low-degree function other
than the true DEEP quotient, which the DEEP checks must miss at all theirs.
The error is therefore at most the larger of the two per-set errors plus
the commit-phase terms. It is not the error of `2 n_q` queries, because
the two sets test different failures. Each set gives `n_q` times its
per-query bits, and no more.

Positions are drawn with replacement
([`challenge_index`](../../stark-attest/crates/stark-core/src/transcript.rs#L68-L69 "challenge_index") masks a squeezed
word to the power-of-two domain), so a set can repeat a position. The bound
above counts draws, not distinct positions, and needs no correction.

The per-query bits depend on the decoding regime. `bench/soundness.json`
records 29.2 provable bits under unique decoding (the DEEP set,
[`unique_decoding`](../../stark-attest/bench/soundness.json#L6 "unique_decoding")) and 128
conjectured ([`list_decoding`](../../stark-attest/bench/soundness.json#L8 "list_decoding")); the
Johnson bound and the commit-phase caps for other parameters are in
[`examples/soundness_table.rs`](../../stark-attest/crates/stark-core/examples/soundness_table.rs#L46 "main"). The provable figure is an open release risk
(SC-7 in `docs/release/0.9.4/security.md`).

## (c) The proof-of-work grinding bound

Before the FRI positions are drawn, the prover must find a nonce that gives
the FRI transcript `GRIND_BITS = 16` leading zero bits
([`GRIND_BITS`](../../stark-attest/crates/stark-core/src/attest_params.rs#L45 "GRIND_BITS"),
[`Transcript::grind`](../../stark-attest/crates/stark-core/src/transcript.rs#L98-L100 "grind")),
mixed in before the first position is squeezed. A prover who retries the
FRI transcript to find favourable positions pays about `2^16` hashes per
attempt, so the query error of FRI gains 16 bits against an attacker bounded by
work.

The DEEP positions have no proof-of-work of their own. A prover can obtain
new DEEP positions only by changing what the STARK transcript absorbed
before them: the trace, its composition, or `D`. Each attempt costs a fresh
commitment to a new trace, not one hash. With `2^k` such attempts the DEEP
the error of set grows by `k` bits. `bench/soundness.json`, which
[`examples/kernel_soundness.rs`](../../stark-attest/crates/stark-core/examples/kernel_soundness.rs#L24 "kernel_soundness") writes, gives each set separately with grinding on
the FRI set only, and the figure of the profile as those of the weaker set: 29.2
provable bits under unique decoding and 56.9 under Johnson, both held by
the DEEP set ([`johnson`](../../stark-attest/bench/soundness.json#L7 "johnson")). An earlier record added grinding to both sets as one total
and gave 45.2 ([`correction`](../../stark-attest/bench/soundness.json#L11 "correction")).
