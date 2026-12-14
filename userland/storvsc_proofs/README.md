# storvsc_proofs

Host proofs for the Hyper-V storage driver ([capsule_driver_storvsc](../capsule_driver_storvsc/README.md)) and the shared SCSI serve crate ([nonos_scsi_serve](../nonos_scsi_serve/README.md)). The driver and serve files are the shipping source, mounted by path; only the libc under them is the [shim](libc_shim/README.md), and the host is a model ([`lib.rs`](src/lib.rs#L17 "storvsc")). The model host pairs the `nonos_vmbus` model of the GPADL, open and close with a storage server written from the storvsp host side that Microsoft publishes, cited line by line ([`server.rs`](src/model/server.rs#L17 "storage")). It is a test crate only.

## What it holds

The shipping source runs here unchanged, mounted with `#[path]`:

| Shipping source | Mounted at |
|---|---|
| `userland/capsule_driver_storvsc` (5 files) | [`lib.rs:23`](src/lib.rs#L23 "constants"), [`lib.rs:25`](src/lib.rs#L25 "discover"), [`lib.rs:27`](src/lib.rs#L27 "hba") and 2 more |
| `userland/nonos_scsi` (1 file) | [`mod.rs:26`](src/model/mod.rs#L26 "sim") |
| `userland/nonos_scsi_serve` (4 files) | [`lib.rs:35`](src/lib.rs#L35 "say"), [`lib.rs:37`](src/lib.rs#L37 "server"), [`lib.rs:39`](src/lib.rs#L39 "units") and 1 more |

The crate adds its own model and tests:

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "storvsc") | Mounts the driver and serve files, declares the model and tests |
| [`mod.rs`](src/model/mod.rs#L17 "storage"), [`pages.rs`](src/model/pages.rs#L17 "reading") | The Hyper-V storage host behind the channel; reads and writes the grant by the page numbers it was handed |
| [`server.rs`](src/model/server.rs#L17 "storage") | The storage server on the channel rings, answering from `nonos_scsi` simulated logical units |
| [`util.rs`](src/tests/util.rs#L17 "protocol"), [`flood_host.rs`](src/tests/flood_host.rs#L17 "model") | A host with the channel opened and the protocol started as the capsule setup does it; a host that floods its own ring |

## What it proves

- [`start.rs`](src/tests/start.rs#L17 "protocol") (8 tests): one GPADL over the rings alone, then BEGIN, the newest version the host takes (win10 first, win8.1 from storvsp), properties and END; each refusal, silence or short answer fails the start in bounded time
- [`io.rs`](src/tests/io.rs#L17 "Requests") (16 tests): the scan finds each LUN, reads and writes go by the buffer pages, commands with no data go in band, the host transfer limit bounds the buffer, and a request never answered resets the bus
- [`outcome.rs`](src/tests/outcome.rs#L17 "request") (10 tests): each request is built as Linux `storvsc_queuecommand` builds it and each answer means what Linux takes it to mean, check conditions with their sense
- [`discover.rs`](src/tests/discover.rs#L17 "Microsoft") (3 tests): the channel record on the virtual bus with the SCSI interface is taken with its relid; every other record is passed over
- [`flood.rs`](src/tests/flood.rs#L17 "answers") (1 test): a host that refills its ring forever cannot hold a wait past its deadline

## Run it

```sh
cargo test --manifest-path userland/storvsc_proofs/Cargo.toml
```

Run here on 2026-12-14 with `--offline` and a scratch `CARGO_TARGET_DIR`: 38 tests passed, none failed.
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

## Limits

- The host is a model written from published host and Linux sources; no test here runs under Hyper-V.
- The VMBus channel machinery comes from the `nonos_vmbus` model; the VMBus core itself is proved in [vmbus_proofs](../vmbus_proofs/).
- Only the SCSI answers the `nonos_scsi` simulated units give are exercised; no real disk contents or multipath are covered.
