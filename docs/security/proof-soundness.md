# Soundness of every proof in use

One table for every STARK a NONOS trust path, tool or test checks: who checks it, the provable figure, the conjectured one and whether it hides its witness. The figures are the ones each page or release row of record states; this page restates them and adds none of its own.

Provable means under the Johnson bound, the commit phase counted; where a row sums the errors of every round, the sum is given. Conjectured figures assume correlated agreement up to capacity, which row SC-9 records as disproved, so they are a capacity heuristic, not a security level ([`docs/release/0.9.4/security.md:31`](../release/0.9.4/security.md#supply-chain "SC-9")). The release target is 100 provable bits.

| Proof | Checked by | Provable bits | Conjectured bits | Zero knowledge | Of record |
|---|---|---|---|---|---|
| kernel and loader attestation, format 7 points, still accepted by the gates | the kernel and loader gates, `nox_verify` of NON-OS/STARKs | 78.0 to 78.3, the rounds summed | 126 at most under the Fp2 folds | no | [`security.md:31`](../release/0.9.4/security.md#supply-chain "SC-9") |
| the same gates, format 8, pinned at d3997a7 and the only format enrolment makes | `nox_verify` | 100.39 at its caps, the rounds summed; at least 100 and under 101 in Lean (`format8_sum_100`) | | yes, salted leaves | [`security.md:31`](../release/0.9.4/security.md#supply-chain "SC-9") |
| boot aggregate of the development twin and of every release kernel | the kernel before init, `nox_stark` in this tree | 104.9, 88.9 without grinding, 47.3 under unique decoding | 208 | no: the table, paths and proof are in the clear | [Boot aggregate](boot-aggregate.md) |
| anonymous device attestation | `nonos-device-attest`, verifier of NON-OS/STARKs | about 77.8 on the query phase, not derived again in this tree | | yes, by its page | [`params.rs:39-54`](../../nonos-device-attest/src/params.rs#L39-L54 "N_QUERIES"), [`stark-attestation-checks.md:51`](stark-attestation-checks.md#L51 "nonos-device-attest") |
| v3 attestation trailers, tests and demo only | `userland/stark_proofs` tests and the `stark-attest/web` demo | 56.9, 29.2 under unique decoding | | no | [`security.md:30`](../release/0.9.4/security.md#supply-chain "SC-8") |
| on-chain verifier of the NOX profile, not deployed | `NoxV4Verifier`, behind a flag that cannot release funds | 104.9 on paper, 88.9 without grinding | 208 | | [`security.md:29`](../release/0.9.4/security.md#supply-chain "SC-7") |

The boot aggregate and the on-chain profile share their parameters, `stark-attest/crates/stark-core/src/nox_params.rs`, whose tests fail below 100 provable or 128 conjectured bits. Only the aggregate has a built prover and verifier in this tree; the on-chain figure stays on paper until that verifier is measured.

A proof that is not zero knowledge proves membership and nothing more: whoever holds the blob reads every value it opens. None of the figures above is stated against a quantum prover ([Post-quantum limits](post-quantum-limits.md)).
