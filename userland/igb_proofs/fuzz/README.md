# igb_proofs fuzz

cargo-fuzz targets for the receive path of the igb (82575 to I211) driver, capsule_driver_igb, whose
source [igb_proofs](../README.md) mounts ([`lib.rs:29`](../src/lib.rs#L29 "capsule_driver_igb")).
They link the proof crate with its `fuzzing` feature, the device model `nonos_devmodel` for a fake
BAR, and the libc shim of the proof crate ([`Cargo.toml:18`](Cargo.toml#L18 "fuzzing"),
[`Cargo.toml:19`](Cargo.toml#L19 "nonos_devmodel"), [`Cargo.toml:20`](Cargo.toml#L20 "libc_shim")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`igb_rx`](fuzz_targets/igb_rx.rs#L70 "assert") | Whatever the part writes back into the RX ring and its buffers, through `consume` and `take_batch`, with `rx_wb::parse` over the advanced descriptors: never a panic; a slot taken only with DD set, in ring order; a frame only from a whole, error-free descriptor that does not end a split frame, 1 to `MAX_ETHERNET_FRAME` bytes of its own slot, checked against the model in `igb_rx_model.rs`; a batch inside the caller limits. | nightly ([list](../../../fuzz/targets.json#L511 "igb_rx")) |
| [`igb_rx_reply`](fuzz_targets/igb_rx_reply.rs#L89 "assert") | The OP_RX_PACKET handler through a reply buffer of any size: one reply a request, never longer than its buffer, its header echoing the request; `E_AGAIN` while the head slot is not done; `E_IO` for a slot `consume` lets go or a frame the buffer cannot hold whole; otherwise the length and exactly the frame bytes; every slot taken handed back through RDT. | nightly ([list](../../../fuzz/targets.json#L515 "igb_rx_reply")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/igb_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run igb_rx
```

CI names each target in `fuzz/targets.json` as crate `userland/igb_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"),
under the slug `userland-igb_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`). `igb_rx_model.rs` and
`igb_rx_reply_model.rs` in `fuzz_targets/` are modules the targets include, not targets.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
