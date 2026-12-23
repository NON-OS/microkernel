# nsh_cvm_proofs fuzz

cargo-fuzz targets for the readers of nsh_cvm that take bytes a host
sends: the SEV-SNP endorsement certificates and revocation lists, the SNP
report and the TDX quote, and the Intel collateral; see
[nsh_cvm_proofs](../README.md).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`cvm_x509`](fuzz_targets/cvm_x509.rs) | A certificate read is within the size cap, its validity period runs forward and what its issuer signed lies inside the input; a revocation list read has its next update after its this update. | fuzzed in CI ([list](../../../fuzz/targets.json)) |
| [`cvm_evidence`](fuzz_targets/cvm_evidence.rs) | An SNP report read is exactly the input; a TDX quote read ends with its certification data, whose PEM chain has no trailing zero byte. | fuzzed in CI ([list](../../../fuzz/targets.json)) |
| [`cvm_collateral`](fuzz_targets/cvm_collateral.rs) | A JSON document read is within the document cap; a TCB Info or QE Identity body read keeps its levels within the input; the certificates of a PEM chain lie within it; a document that opens under the recorded TCB chain and Intel root list, at a time inside their windows, carries the signed body of a recorded file byte for byte. | fuzzed in CI ([list](../../../fuzz/targets.json)) |

[`seed.py`](seed.py) seeds each target with the public vectors under
[`../vectors`](../vectors), each with its source in its `SOURCES.md`:
reports, quotes and certificates published from real machines, the
revocation lists and collateral AMD and Intel serve, and a test root,
key and lists made with OpenSSL.

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml) pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nsh_cvm_proofs/fuzz
python3 seed.py --out corpus
cargo +nightly-2026-01-16 fuzz run cvm_x509 corpus/cvm_x509
```
