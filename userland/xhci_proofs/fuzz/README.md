# xhci_proofs fuzz

cargo-fuzz targets for the xHCI event ring, read by the consumers of capsule_driver_xhci that
[xhci_proofs](../README.md) mounts ([`lib.rs:13`](../src/lib.rs#L13 "capsule_driver_xhci")), against
a producer written from the specification ([`Cargo.toml:4`](Cargo.toml#L4 "event"),
[`Cargo.toml:19`](Cargo.toml#L19 "fuzzing")); and for the requests in the inbox of driver.xhci0,
read by the [`protocol`](../src/lib.rs#L16 "pub mod protocol") of the driver.

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`xhci_frame`](fuzz_targets/xhci_frame.rs#L44 "assert") | Any bytes as a request in the inbox: a header is taken only with the magic and version of the wire, its fields from their offsets; a body is handed on only when the header names exactly the bytes after it and no more than any request carries, the cap driven at its edge on every input. | nightly ([list](../../../fuzz/targets.json)) |
| [`xhci_event_ring`](fuzz_targets/xhci_event_ring.rs#L91 "assert") | Rounds of up to four hostile events, some half written, through drain, interrupt-IN polls, bulk and control waits and Enable Slot: no panic; no event read before its cycle bit; dequeue and ERDP right; the drain hands up exactly the events written, in order; a report only from the event naming its own TRB, slot and endpoint. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/xhci_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run xhci_event_ring
cargo +nightly-2026-01-16 fuzz run xhci_frame
```

CI names each target in `fuzz/targets.json` as crate `userland/xhci_proofs` plus each target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"),
under the slug `userland-xhci_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`). The other `xhci_event_ring_*` files in `fuzz_targets/` are
modules of `xhci_event_ring`.

## Limits

- `xhci_event_ring` run for 300 s on 2026-12-23, about 1.8 million rounds, no failure. With the
  consumer cycle kept when the event ring wraps as a planted fault, it failed within 12 s; a target
  checks only what its assertions name.
- `xhci_frame` run for 300 s on 2026-12-23, about 96 million inputs, no failure. Two planted
  faults, the payload cap taken one byte short and a frame longer than its header names let
  through, each failed within 5 s.
