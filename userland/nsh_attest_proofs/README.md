# nsh_attest_proofs

`nsh_attest_proofs` holds [nsh_attest](../nsh_attest/README.md), the nsh/1 client check of a host attestation, to one rule: every check and every refusal is a test. The builders in `src/build` make a whole, valid document, enrolment certificate, registry and policy from one `Spec`; each test changes one field and shows the check refuses with exactly the name the spec gives ([`lib.rs:17`](src/lib.rs#L17 "nsh_attest")). The kernel document encoder and its TCG log replay are compiled from their sources, so client and kernel are held to the same bytes ([`lib.rs:28`](src/lib.rs#L28 "kernel_document")). The document is [NONOSATT v6](../../docs/nsh/nonosatt-v6.md); the check is [nsh-v1-attest](../../docs/nsh/nsh-v1-attest.md).

## What it proves

| Step of the check | Files (tests) | Property |
|---|---|---|
| 1 layout | [`doc_version.rs`](src/tests/doc_version.rs#L17 "version") (6), `doc_lengths.rs` (4), `doc_fields.rs` (4), `numbers.rs` (4) | only version 6 is read; each length within cap and floor; fixed numbers equal the written pages |
| 2 challenge | [`challenge.rs`](src/tests/challenge.rs#L17 "challenge") (3) | the document answers this session challenge |
| 3 quote | [`quote_struct.rs`](src/tests/quote_struct.rs#L17 "quote") (4), `quote_select.rs` (4), `quote_digest.rs` (3), `quote_binding.rs` (2), `quote_sig.rs` (6), `quote_sig_range.rs` (1), `quote_sig_shape.rs` (2), `quote_v3.rs` (2), `quote_v3_order.rs` (1), `p256_kat.rs` (3) | a TPM quote over exactly PCRs 0, 1, 2, 4, 7, 8, 9, 14, bound to the client qualifying data, signed by the document AK; P-256 against RFC 6979 vectors |
| 4 enrolment | [`enrol.rs`](src/tests/enrol.rs#L17 "certificate") (6), `enrol_sig.rs` (3), `enrol_halves.rs` (3), `enrol_boot.rs` (3) | the certificate names this fleet and host, both hybrid halves verify, boot applications are the enrolled ones |
| 5 firmware, log, release | [`log_replay.rs`](src/tests/log_replay.rs#L17 "replay") (3), the other `log_*.rs` (27), `firmware.rs` (1), `release.rs` (5), `release_set.rs` (5) | the TCG log replays to the quoted PCRs; PCR 4 forgeries refused; caps of 1 MiB and 4096 events; PCR 9 picks one accepted release |
| 6 DMA | [`dma.rs`](src/tests/dma.rs#L17 "IOMMU") (2) | an IOMMU is present and enforcing |
| 7 registry and front | [`registry.rs`](src/tests/registry.rs#L17 "registry") (5), `front.rs` (5) | entries fold to the bound root; `nsh.front` holds Network exactly once |
| transport | [`host_proof.rs`](src/tests/host_proof.rs#L17 "HOST_PROOF") (5) | evidence comes only from a `HOST_PROOF` whose two host signatures verify over this transcript |
| policy | [`policy_file.rs`](src/tests/policy_file.rs#L17 "policy") (7), `policy_file_shape.rs` (5), `policy.rs` (3), `policy_releases.rs` (3), `policy_network.rs` (1) | a policy that could admit an unmeasured host is refused before use |
| publish (ADR 0003) | [`publish_quote.rs`](src/tests/publish_quote.rs#L17 "publish") (6), `publish_parse.rs` (4), `publish_signer.rs` (4), `publish_binding.rs` (2), `publish_one_byte.rs` (1) | a publish quote binds this head and developer key and selects PCR 8 and 9 alone |
| whole | [`happy.rs`](src/tests/happy.rs#L17 "passes") (3), the one-byte-change tests (2), `names.rs` (1), `kernel_encoder.rs` (3), `keys_space.rs` (1) | a correct host passes; any one changed byte is refused; every refusal has its own name; the kernel encoder writes what the client reads |

Five fuzz targets in `fuzz/fuzz_targets/` cover the client policy, document, publish document, quote structure and TCG log.

## Run it

```
cargo test --manifest-path userland/nsh_attest_proofs/Cargo.toml
```

Run here on 2026-12-14: 207 tests passed, 0 failed, in about 150 s (`opt-level = 2` in the dev profile, `Cargo.toml`). The fuzz targets were not run here.

## Limits

- Documents are built by the proofs with a P-256 key they hold, not quoted by a TPM; a booted quote is outside this crate.
