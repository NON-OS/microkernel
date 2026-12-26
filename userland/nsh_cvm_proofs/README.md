# nsh_cvm_proofs

`nsh_cvm_proofs` holds [nsh_cvm](../nsh_cvm/README.md) to recorded hardware evidence: SEV-SNP reports recorded on EPYC machines with the VCEKs AMD issued for them, and TDX quotes with the PCK chains they carry, sources listed in `vectors/snp/SOURCES.md` and `vectors/tdx/SOURCES.md` ([`lib.rs:17`](src/lib.rs#L17 "vectors")). Each refusal test changes one thing and shows the check refuses exactly that. The RSA and P-384 arithmetic runs at `opt-level = 2`, as it ships (`Cargo.toml`).

## What it proves

| File | Tests | Property |
|---|---|---|
| [`snp_accept.rs`](src/tests/snp_accept.rs#L23 "milan_a_passes_as_a_milan_vcek_report") | 6 | both recorded Milan reports pass; REPORT_DATA is the labelled digest of the challenge |
| [`snp_refuse.rs`](src/tests/snp_refuse.rs#L17 "refusal") | 6 | each refusal `check` reaches, one change at a time |
| [`snp_fields.rs`](src/tests/snp_fields.rs#L17 "refusals") | 5 | chip id and TCB mismatches a genuine signature cannot reach, shown on `judge` |
| [`snp_roots.rs`](src/tests/snp_roots.rs#L28 "each_ark_signs_itself_its_ask_and_its_asvk") | 4 | each ARK signs itself, its ASK and ASVK; no generation signs another; a flipped pinned byte breaks it |
| [`snp_revoke.rs`](src/tests/snp_revoke.rs#L17 "Revocation") | 4 | the AMD lists admit a report only inside their time; a missing, foreign or altered list is no list |
| [`tdx_accept.rs`](src/tests/tdx_accept.rs#L26 "the_version_4_quote_passes") | 4 | the v4 quote passes; the v5 quote stops at the TCB level, its platform below every level Intel lists |
| [`tdx_refuse.rs`](src/tests/tdx_refuse.rs#L17 "refusal") | 5 | header, certification data, quoting enclave, signature and policy refusals |
| [`tdx_fields.rs`](src/tests/tdx_fields.rs#L35 "seam_and_debug") | 3 | untrusted TDX module, debuggable TD, strict PEM |
| [`tdx_tcb_info.rs`](src/tests/tdx_tcb_info.rs#L36 "the_recorded_files_open_inside_their_window"), [`tdx_qe_identity.rs`](src/tests/tdx_qe_identity.rs#L42 "the_recorded_file_opens_inside_its_window") | 5, 4 | collateral opens in its window under the pinned root; every signed byte counts |
| [`tdx_tcb_grade.rs`](src/tests/tdx_tcb_grade.rs#L17 "TCB"), [`tdx_advisory.rs`](src/tests/tdx_advisory.rs#L34 "a_refused_advisory_refuses_the_quote") | 4, 4 | TCB level edges; advisories named and refusable |
| [`userland/nsh_cvm_proofs/src/tests/tdx_revoke.rs:38`](src/tests/tdx_revoke.rs#L38 "every_accepted_quote_passes_inside_the_lists") | 3 | Intel lists cover the time or refuse; a listed PCK serial is refused |
| [`der_fuzz.rs`](src/tests/der_fuzz.rs#L25 "every_proper_prefix_of_a_certificate_is_refused"), [`json_reader.rs`](src/tests/json_reader.rs#L36 "refused_forms"), [`x509_crl.rs`](src/tests/x509_crl.rs#L26 "times_read_as_seconds_since_1970") | 4, 4, 5 | readers refuse every prefix and non-canonical form and never panic on a changed byte |

## Run it

```
cargo test --manifest-path userland/nsh_cvm_proofs/Cargo.toml
```

Run here on 2026-12-14: 70 tests passed, 0 failed.

## Limits

- Genoa and Turin reports are not among the recorded vectors; only a Turin VCEK is ([`snp_vectors.rs:27`](src/snp_vectors.rs#L27 "TURIN_VCEK")).
- The SEV-SNP revocation refusal uses a test root made with OpenSSL, not an AMD list that revokes ([`snp_revoke.rs:21`](src/tests/snp_revoke.rs#L21 "OpenSSL")).
