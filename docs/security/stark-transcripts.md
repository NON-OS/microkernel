# STARK transcripts: why the two transcripts of the kernel profile are sound

This page is for someone checking a claim: that the kernel attestation
profile in `stark-attest` stays sound although its FRI low-degree test runs
in a transcript of its own, separate from the STARK transcript that binds
the proof context. Parts (b) and (c) are written arguments, reviewed by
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
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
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

## Parts

- [(a) the FRI challenges, (b) independent query sets, (c) the grinding bound](stark-transcripts-arguments.md)
- [The parameters of the NOX profile, and what the NOX profile does instead](stark-transcripts-parameters.md)
