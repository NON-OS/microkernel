# ufs_proofs

Host proofs for the UFS storage driver ([capsule_driver_ufs](../capsule_driver_ufs/README.md)). Its engine and host table are mounted by `#[path]` and run against a register-level model of a UFSHCI host with a UFS device and its logical units behind it ([`lib.rs`](src/lib.rs#L17 "capsule_driver_ufs")). The proofs cover host enable, UIC link startup, UTP transfer requests, UPIUs, device initialisation and SCSI on each unit, and a hostile device that can neither panic nor hang the bring-up. It is a test crate only.

## What it holds

The shipping source runs here unchanged, mounted with `#[path]`:

| Shipping source | Mounted at |
|---|---|
| `userland/capsule_driver_ufs` (2 files) | [`lib.rs:22`](src/lib.rs#L22 "hosts"), [`lib.rs:24`](src/lib.rs#L24 "ufs") |

The crate adds its own model and tests:

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "capsule_driver_ufs") | Mounts the engine and host table, declares model and tests |
| [`mod.rs`](src/model/mod.rs#L17 "register"), [`sim.rs`](src/model/sim.rs#L17 "registers"), [`rig.rs`](src/model/rig.rs#L17 "regions"), [`cfg.rs`](src/model/cfg.rs#L17 "modelled") | The model as the engine `Hw`: registers, clock and the four regions a bring-up is handed; QEMU-like defaults with per-test knobs |
| [`mmio.rs`](src/model/mmio.rs#L17 "register"), [`state.rs`](src/model/state.rs#L17 "registers"), [`uic.rs`](src/model/uic.rs#L17 "commands"), [`doorbell.rs`](src/model/doorbell.rs#L17 "doorbell") | Register file, UIC link startup that fails as often as asked, and a doorbell on slot 0 served from the UTRD |
| [`dev.rs`](src/model/dev.rs#L17 "fDeviceInit"), [`rsp.rs`](src/model/rsp.rs#L17 "answers"), [`lu.rs`](src/model/lu.rs#L17 "logical") | Device answers to NOP OUT and `fDeviceInit`, response UPIUs, and each logical unit |
| [`scsi.rs`](src/model/scsi.rs#L17 "commands"), [`scsi_inquiry.rs`](src/model/scsi_inquiry.rs#L17 "standard"), [`scsi_io.rs`](src/model/scsi_io.rs#L17 "refused"), [`scsi_report.rs`](src/model/scsi_report.rs#L17 "REPORT"), [`scsi_unit.rs`](src/model/scsi_unit.rs#L17 "ATTENTION") | SCSI: REPORT LUNS on the well-known LU, INQUIRY, READ and WRITE (10) and (16), UNIT ATTENTION first |
| [`mem.rs`](src/model/mem.rs#L17 "modelled") | Memory reached by bus address, which in the model is the host address |
| [`ufs_volume.rs`](fuzz/fuzz_targets/ufs_volume.rs#L17 "register") | `ufs_volume`: any bytes as host and device; the bring-up never panics or hangs, and a unit it serves is a real disk |

## What it proves

- [`bring_up_tests.rs`](src/tests/bring_up_tests.rs#L17 "against") (1 test): a whole bring-up against a QEMU-like host and device serves its units
- [`host_tests.rs`](src/tests/host_tests.rs#L17 "never") (4 tests): HCE that never returns, lists never ready and out-of-region DMA each fail the bring-up
- [`link_tests.rs`](src/tests/link_tests.rs#L17 "startup"), [`policy_tests.rs`](src/tests/policy_tests.rs#L17 "question") (6 tests): link startup is retried three times with a host reset between; each question to the device has its own retry rule
- [`device_tests.rs`](src/tests/device_tests.rs#L17 "answered") (4 tests): NOP OUT answered, retried or timed out, and device initialisation
- [`encode_tests.rs`](src/tests/encode_tests.rs#L17 "against") (4 tests): the words the driver builds match JESD223 and JESD220 field by field
- [`luns_tests.rs`](src/tests/luns_tests.rs#L17 "REPORT"), [`unit_tests.rs`](src/tests/unit_tests.rs#L17 "logical") (7 tests): REPORT LUNS is read as single-level LUNs only, and only units that come ready are served
- [`rw_tests.rs`](src/tests/rw_tests.rs#L17 "SYNCHRONIZE"), [`rw_fail_tests.rs`](src/tests/rw_fail_tests.rs#L17 "finishes"), [`bounce_tests.rs`](src/tests/bounce_tests.rs#L17 "transfer") (7 tests): READ, WRITE and SYNCHRONIZE CACHE on a served unit; a refused write, a command never finished, and a transfer too large for the data region failing as Bounce
- [`ocs_tests.rs`](src/tests/ocs_tests.rs#L17 "request"), [`sense_tests.rs`](src/tests/sense_tests.rs#L17 "CONDITION") (2 tests): a failing Overall Command Status fails the request; sense data in either format, and a CHECK CONDITION with none
- [`hostile_tests.rs`](src/tests/hostile_tests.rs#L2 "recalled"), [`wedge_tests.rs`](src/tests/wedge_tests.rs#L17 "finishes") (5 tests): a device whose UPIU headers lie is refused; a request or clear the host never finishes keeps its slot out of use
- [`short_tests.rs`](src/tests/short_tests.rs#L2 "part") (4 tests): a READ or WRITE the device answers GOOD with underflow or overflow fails, an INQUIRY that answers less than it was allowed still brings the unit up
- [`stop_tests.rs`](src/tests/stop_tests.rs#L17 "Stopping"), [`text_tests.rs`](src/tests/text_tests.rs#L17 "waited") (4 tests): the host is stopped before its regions go back; every error line fits its bound and quotes the wait it took

## Run it

```sh
cargo test --manifest-path userland/ufs_proofs/Cargo.toml
```

Run here on 2026-12-14 with `--offline` and a scratch `CARGO_TARGET_DIR`: 44 tests passed, none failed.
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

The `ufs_volume` fuzz target is registered in [`fuzz/targets.json:675`](../../fuzz/targets.json#L675 "ufs_proofs") and runs with `cargo fuzz run ufs_volume` from `userland/ufs_proofs/fuzz` (not run here).

## Limits

- The host and device are a model; no test here runs on UFS hardware, and the capsule README states what has.
- Header layouts the hostile tests use are marked in the source as recalled from JESD220, not checked against the published text.
- The driver holds no power-mode, RPMB or write booster code, so none of those is proved or modelled.
