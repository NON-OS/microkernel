# rtl8821ce_proofs fuzz

cargo-fuzz target for the receive path of the RTL8821CE driver, whose source
[rtl8821ce_proofs](../README.md) mounts ([`Cargo.toml:4`](Cargo.toml#L4 "RTL8821CE"),
[`Cargo.toml:18`](Cargo.toml#L18 "rtl8821ce_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`rtl8821ce_rx`](fuzz_targets/rtl8821ce_rx.rs#L69 "assert") | Whatever the card writes into the RX buffers and reports as its write index, through `poll_one_info`: never a panic; slots taken in ring order up to the index; a frame only from a deliverable descriptor whose frame lies inside its slot and fits the caller's buffer, and exactly the slot's bytes at the frame offset; a CRC or ICV drop counted and no other; every slot taken cleared, re-armed and handed back. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/rtl8821ce_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run rtl8821ce_rx
```

CI names each target in `fuzz/targets.json` as crate `userland/rtl8821ce_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"), under the slug
`userland-rtl8821ce_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`). `rtl8821ce_rx_model.rs` in
`fuzz_targets/` is a module the target includes, not a target.

## Limits

- Not run under cargo-fuzz for this page. On 2026-12-22 a plain build, with no
  coverage instrumentation, ran 2,171,972 inputs in 120 s without a failure: a
  smoke run, not a fuzzing campaign. A target checks only what its assertions name.
