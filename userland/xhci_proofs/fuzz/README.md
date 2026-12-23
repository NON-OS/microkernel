# xhci_proofs fuzz

cargo-fuzz target for the xHCI event ring, read by the consumers of capsule_driver_xhci that
[xhci_proofs](../README.md) mounts ([`lib.rs:13`](../src/lib.rs#L13 "capsule_driver_xhci")), against
a producer written from the specification ([`Cargo.toml:4`](Cargo.toml#L4 "event"),
[`Cargo.toml:18`](Cargo.toml#L18 "fuzzing")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`xhci_event_ring`](fuzz_targets/xhci_event_ring.rs#L91 "assert") | Rounds of up to four hostile events, some half written, through drain, interrupt-IN polls, bulk and control waits and Enable Slot: no panic; no event read before its cycle bit; dequeue and ERDP right; the drain hands up exactly the events written, in order; a report only from the event naming its own TRB, slot and endpoint. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/xhci_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run xhci_event_ring
```

CI names each target in `fuzz/targets.json` as crate `userland/xhci_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"),
under the slug `userland-xhci_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`). The other files in `fuzz_targets/` are
modules of `xhci_event_ring`.

## Limits

- Run for 300 s on 2026-12-23, about 1.8 million rounds, no failure. With the consumer cycle kept
  when the event ring wraps as a planted fault, it failed within 12 s; a target checks only what
  its assertions name.
