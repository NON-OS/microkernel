# nsh_attest_proofs fuzz

cargo-fuzz targets for the parsers of untrusted bytes in nsh_attest: the NONOSATT document, the TCG
event log and its replay, the quote, the publish document and the client policy file
([`Cargo.toml:17`](Cargo.toml#L17 "NONOSATT"), [`Cargo.toml:36`](Cargo.toml#L36 "nsh_attest")); see
[nsh_attest_proofs](../README.md). The log target holds the replay to the kernel copy in
nonos-boot-measure ([`Cargo.toml:21`](Cargo.toml#L21 "nonos-boot-measure")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`attest_doc`](fuzz_targets/attest_doc.rs#L33 "assert") | A parsed document is within `MAX_DOC`, is exactly as long as its fields say, carries the PCR list of K1, and every field lies inside the input. | not fuzzed in CI ([list](../../../fuzz/targets.json#L1493 "attest_doc")) |
| [`attest_tcg_log`](fuzz_targets/attest_tcg_log.rs#L35 "assert") | A log that replays is within both caps, and the kernel replay gives the same PCR 4, last application and event count. | not fuzzed in CI ([list](../../../fuzz/targets.json#L1505 "attest_tcg_log")) |
| [`attest_quote`](fuzz_targets/attest_quote.rs#L27 "assert") | A parsed quote is TPM-generated (magic and type) with every field inside the input and its caps. | not fuzzed in CI ([list](../../../fuzz/targets.json#L1497 "attest_quote")) |
| [`attest_publish`](fuzz_targets/attest_publish.rs#L30 "assert") | A parsed publish document (ADR 0003) is within `MAX_PUB` with its magic and version; one that passes the check names as signer the qualified name of the key it carries. | not fuzzed in CI ([list](../../../fuzz/targets.json#L1501 "attest_publish")) |
| [`attest_client_policy`](fuzz_targets/attest_client_policy.rs#L27 "assert") | `nsh-client-policy/1` under a key id no input can match: every input refused at its shape or at the anchor, never opened. | nightly ([list](../../../fuzz/targets.json#L1318 "attest_client_policy")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nsh_attest_proofs/fuzz
python3 seed.py --out corpus
cargo +nightly-2026-01-16 fuzz run attest_doc
```

CI names each target in `fuzz/targets.json` as crate `userland/nsh_attest_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-nsh_attest_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

[`seed.py`](seed.py#L17 "Seed") writes well-formed bodies into `corpus/<target>/` for every target
but `attest_client_policy`, under `--out` (default `corpus`). No target is seeded in CI. The corpus
stays out of the tree (`.gitignore` line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
- Not fuzzed in CI: `attest_doc`, `attest_tcg_log`, `attest_quote`, `attest_publish`. These run
  only by hand.
- `attest_doc` still asserts the version 5 header `NONOSATT\0\0\0\x05`
  ([`attest_doc.rs:37`](fuzz_targets/attest_doc.rs#L37 "NONOSATT")), while the parser reads
  version 6 only ([`consts.rs:25`](../../nsh_attest/src/consts.rs#L25 "DOC_VERSION")), so the
  first valid document the fuzzer finds trips that assertion.
