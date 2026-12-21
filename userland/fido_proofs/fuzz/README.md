# fido_proofs fuzz

cargo-fuzz target for the reader of a FIDO2 key GetInfo answer and the CBOR items under it,
mounted by [fido_proofs](../README.md) from the driver
([`Cargo.toml:17`](Cargo.toml#L17 "GetInfo"), [`lib.rs:12`](../src/lib.rs#L12 "getinfo")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`fido_getinfo`](fuzz_targets/fido_getinfo.rs#L36 "assert") | Any bytes as a GetInfo answer: the reader never panics; the item length it finds lies inside the bytes; it reads only an answer whose status is success; it keeps at most `MAX_VERSIONS` names, each a slice of the input. | nightly ([list](../../../fuzz/targets.json#L351 "fido_getinfo")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/fido_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run fido_getinfo
```

CI names the target in `fuzz/targets.json` as crate `userland/fido_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs it through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes
unless the entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes").

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree. The nesting the reader follows is bounded by `DEPTH`
([`cbor/item.rs:26`](../../capsule_driver_fido/src/cbor/item.rs#L26 "DEPTH")), so a deep input ends
at that bound.

## Limits

- Run for 120 s on 2026-12-20, about 19 million inputs, no failure; a target checks only what its
  assertions name.
- Only the GetInfo reader is fuzzed; the CTAPHID assembler is covered by the frame sweep of the
  proof crate instead.
