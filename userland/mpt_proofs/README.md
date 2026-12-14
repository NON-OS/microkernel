# mpt_proofs

Host proofs for the LSI Fusion-MPT SCSI driver (`capsule_driver_mpt`). The
driver files and the shared `nonos_scsi_serve` server are mounted with
`#[path]` as they ship; only the libc under them is the
[shim](libc_shim/README.md), and the IOC is a model
([`src/lib.rs:17`](src/lib.rs#L17 "Fusion")). Each SCSI IO request runs on the
simulated logical units of `nonos_scsi`, its DMA grant on host memory
([`Cargo.toml`](Cargo.toml)). No other crate depends on it. The driver page is
the [capsule README](../capsule_driver_mpt/README.md).

## What it holds

| Path | Role |
|---|---|
| [`src/lib.rs`](src/lib.rs#L24 "constants") | mounts constants, discover, frame, handshake, hba, ioc, regs and wait from the driver, and say, server, units and wire from `nonos_scsi_serve` |
| [`src/model.rs`](src/model.rs#L27 "sim") | an MPI 1.x IOC as QEMU mptsas and VirtualBox LsiLogic answer: doorbell, handshake, request FIFO, reply post and free FIFOs |
| [`src/tests/util.rs`](src/tests/util.rs#L30 "REPLY") | an IOC with the driver up on it, and hand-built requests |

## What it proves

| File | Property | Cite |
|---|---|---|
| `bring_up.rs` | IOC FACTS, IOC INIT, reply frames and port enable go in order; an operational IOC is reset first; each refusal is named | [order](src/tests/bring_up.rs#L31 "facts_init_reply_frames_and_port_enable_in_order"), [reset](src/tests/bring_up.rs#L54 "an_operational_ioc_is_reset_first"), [refusals](src/tests/bring_up.rs#L63 "refusals") |
| `bring_up.rs` | a doorbell in use is left alone; an older IOC with shorter facts is enough | [in use](src/tests/bring_up.rs#L89 "a_doorbell_in_use_is_left_alone") |
| `bring_up.rs` | the scan covers the devices of the IOC by target then LUN, and never sends a target past them | [scan](src/tests/bring_up.rs#L114 "the_scan_covers_the_iocs_devices_and_names_by_target_then_lun"), [past](src/tests/bring_up.rs#L128 "a_target_past_the_iocs_devices_is_never_sent") |
| `frame.rs` | any request frame size from one SGE to the request region of the grant brings the IOC up, 128 words among them | [frame](src/tests/frame.rs#L27 "the_edges_of_the_rule") |
| `io.rs` | a read frame carries target, LUN, CDB, sense and one SGE; contexts count up; every IOC status is mapped | [read](src/tests/io.rs#L26 "a_read_frame_carries_target_lun_cdb_sense_and_one_sge"), [status](src/tests/io.rs#L70 "ioc_statuses") |
| `io.rs` | a request never completed resets the IOC and the next works once; an IOC that does not come back is given up on | [stuck](src/tests/io.rs#L127 "a_request_never_completed_resets_the_ioc_and_the_next_works_once"), [gone](src/tests/io.rs#L141 "an_ioc_that_does_not_come_back_is_given_up_on") |

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/mpt_proofs/Cargo.toml
```

Run on 2026-12-14: 20 tests passed, 0 failed, in 44 s including the build.

## Limits

The IOC model follows MPI 1.x as QEMU and VirtualBox answer it, not a physical
SAS controller; MPI 2.x parts are not covered. No boot is run here.
