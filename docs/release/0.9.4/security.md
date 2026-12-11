# 0.9.4 rows: security, supply chain, release

Roadmap: [supply-chain.md](../../roadmap/supply-chain.md),
[release-process.md](../../roadmap/release-process.md); findings in
[audit-response.md](../../security/audit-response.md) and
[holes.md](../../security/holes.md).

## Security

| Row | Gate | Area | Status |
|---|---|---|---|
| SEC-1 | a threat model for each part: kernel, boot chain, the thought, Memory, the Mesh, the bot, the Agora, the M5 | release | open |
| SEC-2 | every trust-path change reviewed within hours, the review recorded with the commit | release | built |
| SEC-3 | fuzzing continuous on every parser and device boundary; the target list checked against the parsers in the tree | release | open |
| SEC-4 | fuzz crashes triaged within a day; each fixed or a row in holes.md | release | open |
| SEC-5 | the attack suite: every row proven on a booted image (S2). `tools/nonos-selftest --only attest` passed on KVM (kernel.bin sha256 6eca05ea…e48104, BOOTX64.EFI 7454311c…62a8f3e2ce, attest.log c4858b93…e32221): the kernel spawn gate refused trailer-flip (STARK proof, code 7), trailer-extra-cap, trailer-kernel-kind and trailer-stale-epoch, and ML-DSA-65 and signature checks passed. Not yet proven booted: kernel-replay, which needs a TPM counter (none under QEMU, so the floor reads Unprotected), and chainload, which has no path in the loader | release | open |
| SEC-6 | holes.md at zero open HIGH | release | open |
| SEC-7 | a release root removed in Settings stays removed. Today a removal lasts only until an older copy of `/nonos/lock/release-roots.sealed` is put back on the disk or the shell is compromised: the kernel restores any list its seal checks, and keeps no counter a boot could compare (`src/security/dev_roots/restore_rule.rs`). The root that comes back is recorded as `restored` in the audit log (`src/security/dev_roots/restore.rs`). The planned fix advances a TPM epoch on every removal, open question 6 of [ADR 0005](../../../adr/0005-release-roots-reset.md) | release | open |

## Supply chain

| Row | Gate | Area | Status |
|---|---|---|---|
| SC-1 | every dependency pinned and vendored; the build runs offline | release | open |
| SC-2 | cargo-audit and cargo-deny clean | release | open |
| SC-3 | an SBOM per release image | release | open |
| SC-4 | the release image rebuilt by a second machine to the same digest (O-I3) | release | open: two builds of cb91f77aab on one machine (`tools/nonos-image-twice --profile city`) differ in 136 bytes (f3987f76…5976 and d9fb0ad8…7dac): the GPT disk and partition GUIDs and their CRCs, which `nonos-mk-usb-img` in mk/20-build.mk draws at random, and FAT entry timestamps from the build clock (STARTUP.NSH, two directories, one firmware file). Every other byte matches. The aarch64 ESP is byte-identical across two clean builds of fa813933f3 |
| SC-5 | no binary without a recorded source and hash | release | open |
| SC-6 | third-party licences listed; AGPL obligations met in the image and the source release | release | open |
| SC-7 | an on-chain STARK verifier releases bonds or funds only at a provable soundness the deployer has set. Target set: at least 100 provable bits under the Johnson bound, commit-phase error included, and 128 conjectured. The parameters of the NOX profile (`stark-attest/bench/soundness-nox.json`) give 104.9 provable bits with grinding, 88.9 without, and 208 conjectured, so far on paper; until a built NOX verifier meets the target, measured within the 24,576-byte limit with calldata, it stays behind a flag that cannot release funds (E-7). Built so far: the v4 verifier in Vyper (`nox/vyper/src/v4_*.vy`: calldata decode, shared-path Merkle openings, format-7 transcript, radix-8 FRI, DEEP, composition at z, program image held to a pinned keccak256), each with Python reference tests and vectors; assembled as `NoxV4Verifier` (19,732 bytes) with `NoxV4Openings` (10,644 bytes) at an address fixed at deployment, both within the limit. The three attestation proofs v4 pins verify end to end, and changed bytes, words and images are refused (`nox/vyper/tests/test_v4_verifier.py`). Measured: 14,302,344 gas for a 115,024-byte proof, calldata excluded, and 118,804 calldata bytes (1.90M gas at 16 per byte, 4.75M at the EIP-7623 floor). It verifies the point of v4, 78 provable bits with the round errors summed (78.0 to 78.3 by STARKs' calculator), so `RELEASES_FUNDS` is the constant False. The verifier trusts the answer of the openings contract. So at deployment it refuses any contract whose code hash is not `OPENINGS_CODEHASH`, the keccak256 of `NoxV4Openings` as the pinned compiler builds it. A test recompiles it and compares the hash, and shows that a contract answering True to every check is refused at that address. Open: the same verifier for the Fp4 (v2) point once NON-OS/STARKs carries it (`docs/security/kernel-profile-v2.md`) | release | open |
| SC-8 | the v3 attestation profile of stark-attest: legacy, on no production trust path. The kernel and bootloader gates verify with `nox_verify` (SC-9); in this tree v3 trailers are read only by `userland/stark_proofs` tests and the `stark-attest/web` demo. Its corrected record (`stark-attest/bench/soundness.json`) gives 29.2 provable bits under unique decoding and 56.9 under Johnson, held by the DEEP query set; it stays open until v3 is retired or relabelled as demonstration only | release | open |
| SC-9 | the kernel and bootloader attestation gates verify at the release soundness target. Open risk: `nox_verify` from NON-OS/STARKs at a41bb8bb0dac (`Cargo.lock`) gives, at its attestation point, 80 provable bits and 184 conjectured (PARAMS.md section 3; docs/12-soundness.md section 2): the query phase is about 100 bits, and the Fp2 fold and DEEP rounds hold the provable figure at 80, below the 100 the release set. The design to reach it is `docs/security/kernel-profile-v2.md`. Correction from the NON-OS/STARKs soundness calculator (`stark_params`, d4b9a61, held by CI to every published figure): the published conjectured figures (142, 139, 135, 184) count the queries only; under the conjecture the Fp2 folds cap every deployed point at 126 bits, and Fp2 challenges cannot reach 100 provable bits at any practical query count. Challenges from the cubic extension of Goldilocks reach 100 provable and 128 conjectured (54 queries at rate 2^-3, or 27 at 2^-6), as proof format 8, under review before any pin. Second correction (calculator 9c01615, which sums the round errors: composition, out-of-domain, DEEP, one fold per FRI layer, and query): the 80 above is the weakest round alone; summed, the deployed format 7 points give 78.0 to 78.3 provable bits. On the same sum, format 8 gives 100.39 provable bits at its caps (C ≤ 1024, d ≤ 16, n ≤ 2^19, N ≤ 2^22, L ≤ 6; query 54 at rate 2^-3, grinding 20), bound by the query round, with the query-index draw an exact mask and so free of bias (`formal/Formal/Stark/Soundness.lean`, `IndexBias.lean`, `Hybrid.lean`). Format 8 is not pinned: its EVM verifier gas is not yet measured; zero knowledge is in (salted leaves, NON-OS/STARKs 2e2563f). Third correction: every conjectured figure in this row and in SC-7 (the 128 target, 182, 184, 142, 139, 135, 126) assumes correlated agreement up to capacity, which is disproved (Crites and Stewart, ePrint 2025/2046; ePrint 2026/782 for prime-field multiplicative subgroups). These figures are a capacity heuristic, not a security level, until restated against a conjecture that survives (list-decoding capacity). The provable figures (Johnson radius, BCIKS20) are unaffected | release | open |

## Incidents and release

| Row | Gate | Area | Status |
|---|---|---|---|
| REL-1 | a private way to report a vulnerability, documented and tested | release | open |
| REL-2 | a fix shipped as a signed update; an advisory in the documented format | release | open |
| REL-3 | version numbers and a plain-English changelog | release | open |
| REL-4 | this release table attached to the release | release | open |
| REL-5 | signed images and checksums, signed by the release signer | release | open |
| REL-6 | the recorded run of the release image | release | open |
| REL-7 | 24 hours under load with no crash (existing SOAK) | release | open |
| REL-8 | the full gate (`tools/kvm-host/gate.sh`) passed at the release commit | release | open |
| REL-9 | every capsule whose grant changed since the last seal resealed by the release signer ([next-seal.md](../next-seal.md#capsules-whose-grant-changed): browser), and `tools/nonos-preflight` `PENDING` empty | release | open |
