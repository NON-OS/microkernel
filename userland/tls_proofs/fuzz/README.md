# tls_proofs fuzz

cargo-fuzz targets for the TLS stack parsers of server bytes, mounted from nonos_tls by
[tls_proofs](../README.md): the DER walker, the certificate readers, the chain check, record
framing, the server hello and the in-process crypto backend
([`Cargo.toml:17`](Cargo.toml#L17 "DER"), [`Cargo.toml:33`](Cargo.toml#L33 "tls_proofs"),
[`Cargo.toml:35`](Cargo.toml#L35 "inproc-crypto")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`tls_cert`](fuzz_targets/tls_cert.rs#L43 "assert") | The DER walker and certificate readers never panic or point outside their input, and no byte string chains to a trusted root; that would be a forgery. The reason the error page is worded from never panics, names a wrong host first, and calls a leaf that holds no public key unreadable. | nightly, seeded ([list](../../../fuzz/targets.json)) |
| [`tls_record`](fuzz_targets/tls_record.rs#L35 "assert") | Record framing never panics and every framed record ends inside the input; the server hello key share is read without a panic. The application record reader, over the bytes raw and sealed under real keys in records of the size and inner type they ask: no panic, only what was sealed is read, nothing after a damaged record, and the same in two parts as whole. | nightly, seeded ([list](../../../fuzz/targets.json)) |
| [`tls_flight`](fuzz_targets/tls_flight.rs#L42 "assert") | A server flight sealed under real handshake keys by the played server of [`src/hostile_flight.rs`](../src/hostile_flight.rs): the bytes are the messages after the ServerHello, cut into records, with a correct Finished, an alert, a flipped bit, a raw tail or a cut as they ask. No panic, a complete flight ends inside the bytes, two parts end where whole does, nothing verifies unsigned, and a read holds at most four times the flight and 256 KiB at once. | nightly, seeded ([list](../../../fuzz/targets.json)) |
| [`tls_inproc_verify`](fuzz_targets/tls_inproc_verify.rs#L45 "assert") | RSA, ECDSA P-256 and P-384 verify and X25519: no panic; both sides agree; `out` untouched on a refused point; a signature made from the input verifies and one bit flipped does not. | nightly ([list](../../../fuzz/targets.json)) |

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
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"),
under the slug `userland-tls_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

[`seed.py`](seed.py#L18 "Write") writes the chain of the re-signing gateway as a TLS Certificate
body and every fixture certificate into `corpus/tls_cert/`. Into `corpus/tls_flight/` it writes the
37 hostile flights that `../src/fixtures/hostile.txt` lists in hex with their outcomes, and into
`corpus/tls_record/` their messages alone. CI seeds all three with it. The corpus
stays out of the tree (`.gitignore` line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
