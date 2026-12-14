# uas_proofs

Host proofs for `nonos_uas`, the USB Attached SCSI layer that [capsule_driver_usb_msc](../capsule_driver_usb_msc/README.md) links. It runs the crate as a dependency against a USB 2 and a SuperSpeed UAS disk built a descriptor at a time, and a SCSI command of its own ([`lib.rs`](src/lib.rs#L2 "SuperSpeed")). The proofs show which interfaces are taken as UAS, what bytes each information unit (IU) carries, and that a command ends with exactly the status a sound host would give, whatever one lie the status pipe tells. It is a test crate only.

## What it holds

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L2 "SuperSpeed") | Declares the disks and tests |
| [`disks.rs`](src/disks.rs#L2 "configuration") | Disk configurations: BOT alternate 0 with a bulk pair, UAS alternate 1 with four bulk endpoints and Pipe Usage descriptors |
| [`mod.rs`](src/status_sweep/mod.rs#L2 "exchanges"), [`build.rs`](src/status_sweep/build.rs#L2 "unverified"), [`model.rs`](src/status_sweep/model.rs#L2 "command") | Seeded sound exchanges and the rule a sound host keeps, stated apart from `nonos_uas` |
| [`lie.rs`](src/status_sweep/lie.rs#L2 "command"), [`lies.rs`](src/status_sweep/lies.rs#L2 "command"), [`ready.rs`](src/status_sweep/ready.rs#L2 "READY"), [`rng.rs`](src/status_sweep/rng.rs#L2 "generator") | One lie told per exchange, what it must leave, and the seeded generator |

## What it proves

- [`pipes_tests.rs`](src/pipes_tests.rs#L2 "alternate") (3 tests): a high-speed or SuperSpeed disk names its four pipes on alternate 1 with bursts and streams; BOT only, or a pipe missing or misdirected, is no UAS
- [`iu_tests.rs`](src/iu_tests.rs#L2 "Management") (4 tests): a Command IU carries tag, LUN and CDB, a Task Management IU names its task, only status IUs are read in, and tags start at 1 and come back
- [`exchange_tests.rs`](src/exchange_tests.rs#L2 "exchange") (3 tests): on USB 2 the command waits for READ READY, with streams the data moves at once, and an IU out of turn fails the command with the Response code
- [`dropped_tests.rs`](src/dropped_tests.rs#L2 "Response") (3 tests): IUs under another tag or after the command ended are let go and counted, never taken as status; a device sending only those is given up on after `DROPS_MAX`; the sense length stays inside the IU
- [`status_sweep_tests.rs`](src/status_sweep_tests.rs#L2 "exchanges") (2 tests): every sound exchange ends with its status and sense, and after any one lie the command comes to exactly what the rule and the lie say

## Run it

```sh
cargo test --manifest-path userland/uas_proofs/Cargo.toml
```

Run here on 2026-12-14 with `--offline` and a scratch `CARGO_TARGET_DIR`: 15 tests passed, none failed.
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

## Limits

- The UAS layouts in the disks and the sweep model are written from the UAS 1.0 specification as recalled, and the source marks them unverified ([`disks.rs`](src/disks.rs#L2 "configuration")).
- No USB host controller or real disk is involved; transfers are handed to `nonos_uas` directly.
- The SCSI layer above UAS and the BOT fallback are proved in [usb_msc_proofs](../usb_msc_proofs/), not here.
