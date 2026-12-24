# rtl8139_proofs fuzz

cargo-fuzz target for what the RTL8139 writes into its receive ring, read by the receive path of
the driver that [rtl8139_proofs](../README.md) mounts
([`lib.rs:37`](../src/lib.rs#L37 "rx/mod.rs")) against the part it models
([`Cargo.toml:31`](Cargo.toml#L31 "fuzzing")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`rtl8139_rx`](fuzz_targets/rtl8139_rx.rs#L61 "assert") | Any bytes as the ring, read from any dword position for up to sixteen frames: a frame is handed up only under a good status and a raw length a real frame carries, its length that less the CRC and no longer than Ethernet or the buffer, its bytes those after its header, the position then on the next dword past it; a header no frame carries starts receive over at 0; a good frame too long to take is passed over; the position stays a dword inside the ring. The link may be asked before any frame with the cable in or out: the answer is the register's, the console names the card and says the state once for the first answer and each change, and receive does not move. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/rtl8139_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run rtl8139_rx
```

CI names the target in `fuzz/targets.json` as crate `userland/rtl8139_proofs` plus its target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs it through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run").

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
[`.gitignore`](.gitignore#L2 "corpus") keeps out of the tree.

## Limits

- Run for 300 s on 2026-12-23, about 12.6 million inputs, no failure. Two planted faults, the
  buffer of the caller left out of the length check and the next header aligned to two bytes, each
  failed within 2 s.
- With the link asked between frames, run for 300 s on 2026-12-24, about 6.4 million inputs, no
  failure. Three planted faults, only the first state said, the state said never kept, and the
  line read the wrong way round, each failed within 60 s.
- The part is the model of the proof crate: what is written reads back, and the receive buffer is
  never empty. Interrupt errors and the transmit path are covered by the tests of the proof crate.
