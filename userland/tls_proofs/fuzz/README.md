# tls_proofs fuzz

cargo-fuzz targets for the TLS stack parsers of server bytes, mounted from nonos_tls by
[tls_proofs](../README.md): the DER walker, the certificate readers, the chain check, record
framing, the server hello and the in-process crypto backend
([`Cargo.toml:17`](Cargo.toml#L17 "DER"), [`Cargo.toml:33`](Cargo.toml#L33 "tls_proofs"),
[`Cargo.toml:35`](Cargo.toml#L35 "inproc-crypto")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`tls_cert`](fuzz_targets/tls_cert.rs#L37 "assert") | The DER walker and certificate readers never panic or point outside their input, and no byte string chains to a trusted root; that would be a forgery. | nightly, seeded ([list](../../../fuzz/targets.json#L41 "tls_cert")) |
| [`tls_record`](fuzz_targets/tls_record.rs#L29 "assert") | Record framing never panics and every framed record ends inside the input; the server hello key share is read without a panic. | nightly ([list](../../../fuzz/targets.json#L46 "tls_record")) |
| [`tls_inproc_verify`](fuzz_targets/tls_inproc_verify.rs#L45 "assert") | RSA, ECDSA P-256 and P-384 verify and X25519: no panic; both sides agree; `out` untouched on a refused point; a signature made from the input verifies and one bit flipped does not. | nightly ([list](../../../fuzz/targets.json#L50 "tls_inproc_verify")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/tls_proofs/fuzz
python3 seed.py --out corpus/tls_cert
cargo +nightly-2026-01-16 fuzz run tls_cert
```

CI names each target in `fuzz/targets.json` as crate `userland/tls_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"),
under the slug `userland-tls_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

[`seed.py`](seed.py#L18 "Write") writes the chain of the re-signing gateway as a TLS Certificate
body and every fixture certificate into `corpus/tls_cert/`; CI seeds `tls_cert` with it. The corpus
stays out of the tree (`.gitignore` line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
