# city_agora fuzz

cargo-fuzz targets for the Agora wire of the City in [city_agora](../README.md): any bytes as an
Agora frame, and any batch net.nym could hand the City ([`Cargo.toml:17`](Cargo.toml#L17 "Agora"),
[`Cargo.toml:32`](Cargo.toml#L32 "city_agora")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`ncty`](fuzz_targets/ncty.rs#L29 "assert") | Any bytes as an NCTY frame: refused with words of its own, or read as the frame whose bytes are the input, byte for byte, at most `MAX_FRAME`; no two inputs read as one frame. | nightly ([list](../../../fuzz/targets.json#L683 "ncty")) |
| [`inbound`](fuzz_targets/inbound.rs#L36 "assert") | Any batch, reassembled into messages and handled as a peer sent it with a visit open: never a panic, no message past `JOIN_MAX`, at most one review taken from one message, never more peers than `PEERS_MAX`. | nightly ([list](../../../fuzz/targets.json#L687 "inbound")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/city_agora/fuzz
cargo +nightly-2026-01-16 fuzz run ncty
```

CI names each target in `fuzz/targets.json` as crate `userland/city_agora` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"),
under the slug `userland-city_agora-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

A corpus is committed: `corpus/ncty/` (33 files), `corpus/inbound/` (295 files).
`cargo fuzz run <target>` reads and grows `corpus/<target>/`, so a run starts from these inputs;
there is no seed script.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
