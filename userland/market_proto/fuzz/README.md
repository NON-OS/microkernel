# market_proto fuzz

cargo-fuzz targets for the reply readers of the market in [market_proto](../README.md):
OP_GET_LINUX_POLICY, read by market_proto and by the copy of the kernel, and every other reader the
app store runs over a reply ([`Cargo.toml:17`](Cargo.toml#L17 "linux_policy"),
[`Cargo.toml:33`](Cargo.toml#L33 "nonos_market_proto")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`linux_policy`](fuzz_targets/linux_policy.rs#L36 "assert") | Neither reader panics, the two agree on every byte string, what they accept is exactly what the market writer sends for it, and init takes it only for the pin it was made for. | nightly, seeded ([list](../../../fuzz/targets.json#L113 "linux_policy")) |
| [`catalogue`](fuzz_targets/catalogue.rs#L45 "assert") | Catalogue list, app, ids, release and escrow, commerce, logo, readiness gates and the reply framing: none panics; a catalogue list re-encodes to exactly the bytes read; a logo is accepted only as the writer sends it. | nightly ([list](../../../fuzz/targets.json#L118 "catalogue")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/market_proto/fuzz
python3 seed.py --out corpus/linux_policy
cargo +nightly-2026-01-16 fuzz run linux_policy
```

CI names each target in `fuzz/targets.json` as crate `userland/market_proto` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"),
under the slug `userland-market_proto-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

[`seed.py`](seed.py#L17 "Write") writes one OP_GET_LINUX_POLICY v2 reply of each kind into
`corpus/linux_policy/`; CI seeds `linux_policy` with it. The corpus stays out of the tree
(`.gitignore` line 2, `corpus/*`).

A corpus is committed: `corpus/catalogue/` (373 files). `cargo fuzz run <target>` reads and grows
`corpus/<target>/`, so a run starts from these inputs; there is no seed script. `.gitignore` line 2
(`corpus/*`) keeps any other corpus out.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
