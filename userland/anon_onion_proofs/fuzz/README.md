# anon_onion_proofs fuzz

cargo-fuzz targets for the readers of net.anon over what the network sends, compiled by
[anon_onion_proofs](../README.md): onion service descriptors and their layers, cells, consensus and
microdescriptor documents, and the replies to an introduction and a rendezvous
([`Cargo.toml:19`](Cargo.toml#L19 "descriptors"),
[`Cargo.toml:36`](Cargo.toml#L36 "anon_onion_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`anon_descriptor`](fuzz_targets/anon_descriptor.rs#L41 "assert") | A descriptor and each layer inside it (introduction points, proof-of-work line, client authorization block, key lines): none panics or reads past its input, and no introduction point comes back, since each needs certificates signed by a key the fuzzer does not hold. | nightly ([list](../../../fuzz/targets.json)) |
| [`anon_network`](fuzz_targets/anon_network.rs#L35 "assert") | Cells, relay messages, introduction and rendezvous replies, an HSDir HTTP answer, a directory answer and the document it inflates to, consensus and microdescriptor documents: none panics, a cell parse never claims more bytes than it was given, and a directory document comes only from a 200 answer and never past `INFLATED_MAX`. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/anon_onion_proofs/fuzz
python3 seed.py --out corpus
cargo +nightly-2026-01-16 fuzz run anon_descriptor
```

CI names each target in `fuzz/targets.json` as crate `userland/anon_onion_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-anon_onion_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

[`seed.py`](seed.py#L18 "Write") writes one corpus per target under the directory `--out` names,
from the vectors of the proofs: signed descriptors, one with a proof-of-work line, the Tor
bad-signature one, consensus and microdescriptor documents, cells and HTTP answers. Neither target
is seeded in CI. The corpus stays out of the tree (`.gitignore` line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
- Not fuzzed in CI: `anon_descriptor`, `anon_network`. These run only by hand.
